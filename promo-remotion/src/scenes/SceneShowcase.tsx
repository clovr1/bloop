import React from 'react';
import {Audio} from '@remotion/media';
import {AbsoluteFill, Easing, Img, Sequence, interpolate, staticFile, useCurrentFrame, useVideoConfig} from 'remotion';
import {CLAMP, COLORS, FONT, sp} from '../brand';
import {Cursor} from '../components/Cursor';

// Scene 3 (6–13 s): one island at the top of a desktop turns into Bloop's three best features.
// The pictures inside the island are real renders from the app (promo/assets/ui in the repo).

type StateKey = 'pill' | 'player' | 'lyrics' | 'card' | 'wifi' | 'speaker' | 'battery';

const STATES: Record<StateKey, {src: string; w: number; h: number}> = {
	pill: {src: 'ui/pill.png', w: 600, h: 100},
	player: {src: 'ui/player.png', w: 900, h: 490.5},
	lyrics: {src: 'ui/ly_dim.png', w: 900, h: 522},
	card: {src: 'ui/card.png', w: 900, h: 175},
	wifi: {src: 'ui/status0.png', w: 680, h: 110},
	speaker: {src: 'ui/status1.png', w: 750, h: 140},
	battery: {src: 'ui/status3.png', w: 680, h: 110},
};

// When the island changes shape (frames inside this scene).
const TIMELINE: {at: number; key: StateKey}[] = [
	{at: 0, key: 'pill'},
	{at: 56, key: 'player'},
	{at: 112, key: 'lyrics'},
	{at: 162, key: 'card'},
	{at: 230, key: 'pill'},
	{at: 268, key: 'wifi'},
	{at: 318, key: 'speaker'},
	{at: 368, key: 'battery'},
];

const TAPS = [52, 222];

type Feature = {at: number; out: number; kicker: string; title: string[]};

const FEATURES: Feature[] = [
	{at: 0, out: 150, kicker: '01  Music + live lyrics', title: ['Your', 'song,', 'live', 'at', 'the', 'top.']},
	{at: 156, out: 256, kicker: '02  Notifications', title: ['Every', 'ping', 'in', 'one', 'tidy', 'card.']},
	{at: 262, out: 9999, kicker: '03  Status pills', title: ['Wi-Fi,', 'Bluetooth,', 'battery.', 'At', 'a', 'glance.']},
];

const ISLAND_TOP = 650;
const LYRIC_WIPE = {from: 126, to: 206, x0: 76 / 1200, x1: 1006 / 1200};

// The notification card, rebuilt from card.png in HTML so its parts can arrive one after another.
// Generic sender and icon: no real person or messaging brand.
const NotificationCard: React.FC<{frame: number; fps: number}> = ({frame, fps}) => {
	const icon = sp(frame, fps, 6);
	const name = sp(frame, fps, 12);
	const message = interpolate(frame, [16, 40], [0, 1], {...CLAMP, easing: Easing.out(Easing.cubic)});
	const time = sp(frame, fps, 24);
	return (
		<div style={{position: 'absolute', inset: 0, display: 'flex', alignItems: 'center', gap: 30, padding: '0 40px', color: '#fff'}}>
			<div
				style={{
					width: 106,
					height: 106,
					flex: 'none',
					borderRadius: 30,
					background: `linear-gradient(145deg, ${COLORS.green}, #1f9d55)`,
					display: 'flex',
					alignItems: 'center',
					justifyContent: 'center',
					scale: String(interpolate(icon, [0, 1], [0.4, 1])),
					opacity: interpolate(icon, [0, 0.3], [0, 1], CLAMP),
				}}
			>
				<svg width={58} height={58} viewBox="0 0 24 24" fill="#fff">
					<path d="M12 3.5c-5 0-9 3.4-9 7.6 0 2.4 1.3 4.5 3.3 5.9L5.6 20.5l4-2c.8.2 1.6.3 2.4.3 5 0 9-3.4 9-7.7S17 3.5 12 3.5z" />
				</svg>
			</div>
			<div style={{display: 'flex', flexDirection: 'column', gap: 6, minWidth: 0, flex: 1}}>
				<div
					style={{
						fontSize: 44,
						fontWeight: 700,
						translate: `0px ${interpolate(name, [0, 1], [24, 0])}px`,
						opacity: interpolate(name, [0, 0.4], [0, 1], CLAMP),
					}}
				>
					Alex
				</div>
				<div
					style={{
						fontSize: 37,
						fontWeight: 400,
						color: COLORS.grey,
						whiteSpace: 'nowrap',
						clipPath: `inset(0 ${(1 - message) * 100}% 0 0)`,
					}}
				>
					Are you coming tonight? We are at t…
				</div>
			</div>
			<div
				style={{
					position: 'absolute',
					right: 62,
					top: 34,
					fontSize: 34,
					color: '#6e6e73',
					opacity: interpolate(time, [0, 0.5], [0, 1], CLAMP),
				}}
			>
				now
			</div>
		</div>
	);
};

const Island: React.FC<{frame: number; fps: number}> = ({frame, fps}) => {
	let w = STATES[TIMELINE[0].key].w;
	let h = STATES[TIMELINE[0].key].h;
	for (let i = 1; i < TIMELINE.length; i++) {
		const p = sp(frame, fps, TIMELINE[i].at);
		w += (STATES[TIMELINE[i].key].w - STATES[TIMELINE[i - 1].key].w) * p;
		h += (STATES[TIMELINE[i].key].h - STATES[TIMELINE[i - 1].key].h) * p;
	}

	const enter = sp(frame, fps, 2);
	let press = 1;
	for (const t of TAPS) {
		press -= interpolate(frame, [t - 4, t, t + 14], [0, 0.045, 0], CLAMP);
	}

	return (
		<div
			style={{
				position: 'absolute',
				left: 540 - w / 2,
				top: ISLAND_TOP,
				width: w,
				height: h,
				borderRadius: Math.min(h / 2, 72),
				backgroundColor: COLORS.island,
				overflow: 'hidden',
				transformOrigin: '50% 0%',
				scale: String(interpolate(enter, [0, 1], [0.3, 1]) * press),
				translate: `0px ${interpolate(enter, [0, 1], [-160, 0])}px`,
				opacity: interpolate(enter, [0, 0.3], [0, 1], CLAMP),
			}}
		>
			{TIMELINE.map((entry, i) => {
				const s = STATES[entry.key];
				const next = TIMELINE[i + 1];
				const fadeIn = i === 0 ? 1 : interpolate(frame, [entry.at + 4, entry.at + 16], [0, 1], CLAMP);
				const fadeOut = next ? interpolate(frame, [next.at, next.at + 8], [1, 0], CLAMP) : 1;
				const opacity = fadeIn * fadeOut;
				if (opacity <= 0) return null;
				const box: React.CSSProperties = {
					position: 'absolute',
					left: (w - s.w) / 2,
					top: (h - s.h) / 2,
					width: s.w,
					height: s.h,
					opacity,
				};
				if (entry.key === 'card') {
					return (
						<div key={i} style={box}>
							<NotificationCard frame={frame - entry.at} fps={fps} />
						</div>
					);
				}
				if (entry.key !== 'lyrics') {
					return <Img key={i} src={staticFile(s.src)} style={box} />;
				}

				// Karaoke: the current line lights up word by word.
				const wipe = interpolate(frame, [LYRIC_WIPE.from, LYRIC_WIPE.to], [LYRIC_WIPE.x0, LYRIC_WIPE.x1], {
					...CLAMP,
					easing: Easing.inOut(Easing.cubic),
				});
				return (
					<div key={i} style={box}>
						<Img src={staticFile('ui/ly_dim.png')} style={{position: 'absolute', inset: 0, width: '100%', height: '100%'}} />
						<Img
							src={staticFile('ui/ly_lit.png')}
							style={{
								position: 'absolute',
								inset: 0,
								width: '100%',
								height: '100%',
								clipPath: `inset(0 ${(1 - wipe) * 100}% 0 0)`,
							}}
						/>
					</div>
				);
			})}
		</div>
	);
};

const Header: React.FC<{frame: number; fps: number}> = ({frame, fps}) => {
	return (
		<>
			{FEATURES.map((f) => {
				if (frame < f.at - 2 || frame > f.out + 2) return null;
				const out = interpolate(frame, [f.out - 10, f.out], [0, 1], {...CLAMP, easing: Easing.in(Easing.cubic)});
				const kicker = sp(frame, fps, f.at + 2);
				return (
					<div
						key={f.kicker}
						style={{
							position: 'absolute',
							left: 90,
							right: 120,
							top: 250,
							opacity: 1 - out,
							translate: `0px ${-50 * out}px`,
						}}
					>
						<div
							style={{
								fontSize: 36,
								fontWeight: 700,
								letterSpacing: '0.08em',
								textTransform: 'uppercase',
								color: COLORS.orange,
								whiteSpace: 'pre',
								marginBottom: 18,
								opacity: interpolate(kicker, [0, 0.5], [0, 1], CLAMP),
								translate: `${interpolate(kicker, [0, 1], [-40, 0])}px 0px`,
							}}
						>
							{f.kicker}
						</div>
						<div
							style={{
								display: 'flex',
								flexWrap: 'wrap',
								columnGap: 22,
								fontSize: 80,
								fontWeight: 700,
								lineHeight: 1.08,
								letterSpacing: '-0.035em',
								color: COLORS.cream,
							}}
						>
							{f.title.map((word, i) => {
								const p = sp(frame, fps, f.at + 6 + i * 3);
								return (
									<span
										key={i}
										style={{
											display: 'inline-block',
											translate: `0px ${interpolate(p, [0, 1], [60, 0])}px`,
											opacity: interpolate(p, [0, 0.4], [0, 1], CLAMP),
											filter: `blur(${interpolate(p, [0, 1], [8, 0], CLAMP)}px)`,
										}}
									>
										{word}
									</span>
								);
							})}
						</div>
					</div>
				);
			})}
		</>
	);
};

const Desktop: React.FC = () => (
	<AbsoluteFill>
		<AbsoluteFill
			style={{
				backgroundColor: COLORS.desk,
				backgroundImage: `radial-gradient(#2a2a30 1.6px, transparent 1.6px)`,
				backgroundSize: '36px 36px',
			}}
		/>
		<AbsoluteFill style={{background: `linear-gradient(180deg, rgba(107, 42, 74, 0.45) 0%, rgba(26, 26, 31, 0) 38%, rgba(37, 48, 107, 0.35) 100%)`}} />
		{[
			{left: 40, top: 1180, w: 620, h: 470},
			{left: 560, top: 1330, w: 480, h: 380},
		].map((win, i) => (
			<div
				key={i}
				style={{
					position: 'absolute',
					left: win.left,
					top: win.top,
					width: win.w,
					height: win.h,
					borderRadius: 28,
					backgroundColor: '#1d1d23',
					border: '2px solid #2a2a30',
				}}
			>
				<div style={{display: 'flex', gap: 14, padding: 24}}>
					{[0, 1, 2].map((d) => (
						<div key={d} style={{width: 18, height: 18, borderRadius: 9, backgroundColor: '#3a3a42'}} />
					))}
				</div>
			</div>
		))}
		<div
			style={{
				position: 'absolute',
				left: 300,
				width: 480,
				top: 1790,
				height: 76,
				borderRadius: 38,
				backgroundColor: '#1d1d23',
				border: '2px solid #2a2a30',
				display: 'flex',
				alignItems: 'center',
				justifyContent: 'center',
				gap: 26,
			}}
		>
			{[COLORS.orange, '#3a3a42', '#3a3a42', '#3a3a42', '#3a3a42'].map((c, i) => (
				<div key={i} style={{width: 36, height: 36, borderRadius: 11, backgroundColor: c}} />
			))}
		</div>
	</AbsoluteFill>
);

export const SceneShowcase: React.FC = () => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();

	// Camera: settle in, push in on the player, pan across to the card, push in on the status pills.
	const zoom =
		0.9 +
		0.1 * sp(frame, fps, 0) +
		0.05 * sp(frame, fps, 58) -
		0.05 * sp(frame, fps, 160) +
		0.12 * sp(frame, fps, 266);
	const panX = -60 * sp(frame, fps, 160) + 60 * sp(frame, fps, 266) + Math.sin((frame / fps) * 0.9) * 10;
	const panY = 30 * sp(frame, fps, 58) - 30 * sp(frame, fps, 160);

	return (
		<AbsoluteFill style={{backgroundColor: COLORS.desk, overflow: 'hidden', fontFamily: FONT}}>
			{/* background moves at half the camera speed: parallax */}
			<AbsoluteFill
				style={{
					scale: String(1 + (zoom - 1) * 0.5),
					translate: `${panX * 0.5}px ${panY * 0.5}px`,
					transformOrigin: '540px 760px',
				}}
			>
				<Desktop />
			</AbsoluteFill>

			<AbsoluteFill
				style={{
					scale: String(zoom),
					translate: `${panX}px ${panY}px`,
					transformOrigin: '540px 760px',
				}}
			>
				<Island frame={frame} fps={fps} />
				<Cursor
					frame={frame}
					fps={fps}
					appearAt={14}
					hideAt={66}
					taps={[TAPS[0]]}
					path={[
						{frame: 0, x: 940, y: 1560},
						{frame: 18, x: 700, y: 706},
						{frame: 62, x: 980, y: 1300},
					]}
				/>
				<Cursor
					frame={frame}
					fps={fps}
					appearAt={178}
					hideAt={228}
					taps={[TAPS[1]]}
					path={[
						{frame: 0, x: 980, y: 1500},
						{frame: 182, x: 560, y: 742},
						{frame: 232, x: 980, y: 1500},
					]}
				/>
			</AbsoluteFill>

			<Header frame={frame} fps={fps} />

			<Sequence from={TAPS[0]} durationInFrames={30} name="SFX Tap play">
				<Audio src={staticFile('sfx/play.wav')} volume={0.9} />
			</Sequence>
			<Sequence from={162} durationInFrames={100} name="SFX Notification">
				<Audio src={staticFile('sfx/notify.wav')} volume={0.6} />
			</Sequence>
			<Sequence from={TAPS[1]} durationInFrames={30} name="SFX Tap card">
				<Audio src={staticFile('sfx/skip.wav')} volume={0.8} />
			</Sequence>
			<Sequence from={268} durationInFrames={40} name="SFX Wi-Fi">
				<Audio src={staticFile('sfx/status_wifi_on.wav')} volume={0.6} />
			</Sequence>
			<Sequence from={318} durationInFrames={40} name="SFX Bluetooth">
				<Audio src={staticFile('sfx/status_bluetooth_on.wav')} volume={0.6} />
			</Sequence>
			<Sequence from={368} durationInFrames={40} name="SFX Battery">
				<Audio src={staticFile('sfx/battery_charging.wav')} volume={0.6} />
			</Sequence>
		</AbsoluteFill>
	);
};
