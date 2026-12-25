//! Listens to the sound that Windows is playing (WASAPI loopback: a copy of what goes to the speakers, no microphone) and keeps the seven bar
//! heights of the equalizer up to date in `Shared::eq`. Only levels are measured (see `spectrum`): nothing is recorded, stored or sent.
//! It only listens while the equalizer wants it (`Shared::eq_wanted`): music is playing and the setting is on.

use crate::media::Shared;
use crate::spectrum::Analyzer;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Media::Audio::{eMultimedia, eRender, IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, WAVEFORMATEX};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_MULTITHREADED};

pub fn start(shared: Arc<Shared>) {
    let _ = std::thread::Builder::new().name("equalizer".into()).spawn(move || run(shared));
}

/// An open loopback stream on the default speakers.
struct Stream {
    client: IAudioClient,
    capture: IAudioCaptureClient,
    channels: usize,
    float: bool,
    analyzer: Analyzer,
    /// when sound last came in (while nothing plays Windows delivers nothing at all: the bars must still fall)
    last: Instant,
}

impl Stream {
    fn open() -> Option<Stream> {
        unsafe {
            let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
            let dev = e.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
            let client: IAudioClient = dev.Activate(CLSCTX_ALL, None).ok()?;
            let fmt = client.GetMixFormat().ok()?;
            let channels = (std::ptr::addr_of!((*fmt).nChannels).read_unaligned() as usize).max(1);
            let rate = std::ptr::addr_of!((*fmt).nSamplesPerSec).read_unaligned();
            let bits = std::ptr::addr_of!((*fmt).wBitsPerSample).read_unaligned();
            // (the mix format of the speakers is 32-bit float nearly always; 16-bit is read too)
            let float = bits == 32;
            if !(bits == 32 || bits == 16) {
                CoTaskMemFree(Some(fmt as *const WAVEFORMATEX as *const _));
                return None;
            }
            let init = client.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_LOOPBACK, 1_000_000, 0, fmt, None);
            CoTaskMemFree(Some(fmt as *const WAVEFORMATEX as *const _));
            init.ok()?;
            let capture: IAudioCaptureClient = client.GetService().ok()?;
            client.Start().ok()?;
            Some(Stream { client, capture, channels, float, analyzer: Analyzer::new(rate), last: Instant::now() })
        }
    }

    /// Take what has come in since the last time. False when the stream is gone (the speakers were switched, unplugged ...).
    fn drain(&mut self) -> bool {
        unsafe {
            let mut mono: Vec<f32> = Vec::new();
            loop {
                let n = match self.capture.GetNextPacketSize() {
                    Ok(n) => n,
                    Err(_) => return false,
                };
                if n == 0 {
                    break;
                }
                let mut data: *mut u8 = std::ptr::null_mut();
                let mut frames = 0u32;
                let mut flags = 0u32;
                if self.capture.GetBuffer(&mut data, &mut frames, &mut flags, None, None).is_err() {
                    return false;
                }
                let frames_n = frames as usize;
                if flags & 2 != 0 || data.is_null() {
                    // (AUDCLNT_BUFFERFLAGS_SILENT)
                    mono.extend(std::iter::repeat(0.0).take(frames_n));
                } else if self.float {
                    let s = std::slice::from_raw_parts(data as *const f32, frames_n * self.channels);
                    for f in s.chunks_exact(self.channels) {
                        mono.push(f.iter().sum::<f32>() / self.channels as f32);
                    }
                } else {
                    let s = std::slice::from_raw_parts(data as *const i16, frames_n * self.channels);
                    for f in s.chunks_exact(self.channels) {
                        mono.push(f.iter().map(|v| *v as f32 / 32768.0).sum::<f32>() / self.channels as f32);
                    }
                }
                let _ = self.capture.ReleaseBuffer(frames);
            }
            let now = Instant::now();
            if mono.is_empty() {
                // nothing is playing: silence, at the pace of the clock, so the bars sink
                let gap = now.duration_since(self.last);
                if gap >= Duration::from_millis(40) {
                    let n = ((gap.as_secs_f32().min(0.5)) * self.analyzer.rate()) as usize;
                    self.analyzer.push(&vec![0.0; n]);
                    self.last = now;
                }
            } else {
                self.analyzer.push(&mono);
                self.last = now;
            }
            true
        }
    }

    fn levels(&self) -> [f32; crate::spectrum::BANDS] {
        self.analyzer.levels()
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        unsafe {
            let _ = self.client.Stop();
        }
    }
}

fn run(shared: Arc<Shared>) {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
    let mut stream: Option<Stream> = None;
    let mut retry_at = Instant::now();
    loop {
        if !shared.eq_wanted.load(Ordering::Relaxed) {
            stream = None;
            if let Ok(mut g) = shared.eq.lock() {
                *g = None;
            }
            std::thread::sleep(Duration::from_millis(300));
            continue;
        }
        if stream.is_none() && Instant::now() >= retry_at {
            stream = Stream::open();
            if stream.is_none() {
                retry_at = Instant::now() + Duration::from_secs(2);
            }
        }
        if let Some(s) = stream.as_mut() {
            if s.drain() {
                let l = s.levels();
                if let Ok(mut g) = shared.eq.lock() {
                    *g = Some((l, Instant::now()));
                }
            } else {
                stream = None;
                retry_at = Instant::now() + Duration::from_secs(1);
            }
        }
        std::thread::sleep(Duration::from_millis(12));
    }
}
