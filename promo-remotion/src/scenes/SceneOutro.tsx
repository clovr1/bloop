import React from 'react';
import {Audio} from '@remotion/media';
import {AbsoluteFill, Sequence, interpolate, staticFile, useCurrentFrame, useVideoConfig} from 'remotion';
import {CLAMP, COLORS, FONT, sp} from '../brand';
import {BloopLogo} from '../components/BloopLogo';

// Scene 5 (15.5–18 s): clean lockup on cream, the repo handle and a softly pulsing button.

const NAME = 'Bloop';
const CTA_AT = 44;
const PULSE_FROM = 64;
const PULSE_PERIOD = 48;

export const SceneOutro: React.FC = () => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();

	const wipe = sp(frame, fps, 0);
	const logo = sp(frame, fps, 8);
	const handle = sp(frame, fps, 34);
	const cta = sp(frame, fps, CTA_AT);
	const note = sp(frame, fps, 54);

	// A gentle breathing pulse once the button has landed.
	const pulseIn = interpolate(frame, [PULSE_FROM, PULSE_FROM + 14], [0, 1], CLAMP);
	const pulse = 1 + 0.03 * pulseIn * Math.sin(((frame - PULSE_FROM) / PULSE_PERIOD) * Math.PI * 2);

	const rings = [0, 1, 2].map((k) => PULSE_FROM + k * PULSE_PERIOD);

	return (
		<AbsoluteFill style={{backgroundColor: COLORS.orange, fontFamily: FONT, overflow: 'hidden'}}>
			<AbsoluteFill
				style={{
					backgroundColor: COLORS.cream,
					clipPath: `circle(${Math.max(0, interpolate(wipe, [0, 1], [0, 1200]))}px at 540px 960px)`,
				}}
			>
				<div
					style={{
						position: 'absolute',
						left: 540 - 140,
						top: 420,
						width: 280,
						height: 280,
						scale: String(interpolate(logo, [0, 1], [0.4, 1])),
						rotate: `${interpolate(logo, [0, 1], [-12, 0])}deg`,
						opacity: interpolate(logo, [0, 0.3], [0, 1], CLAMP),
					}}
				>
					<BloopLogo id="outro" size={280} sun={sp(frame, fps, 16)} />
				</div>

				<div
					style={{
						position: 'absolute',
						left: 0,
						right: 0,
						top: 735,
						display: 'flex',
						justifyContent: 'center',
						fontSize: 170,
						fontWeight: 700,
						letterSpacing: '-0.045em',
						lineHeight: 1,
						color: COLORS.ink,
					}}
				>
					{NAME.split('').map((ch, i) => {
						const p = sp(frame, fps, 18 + i * 3);
						return (
							<span
								key={i}
								style={{
									display: 'inline-block',
									translate: `0px ${interpolate(p, [0, 1], [70, 0])}px`,
									opacity: interpolate(p, [0, 0.4], [0, 1], CLAMP),
								}}
							>
								{ch}
							</span>
						);
					})}
				</div>

				<div
					style={{
						position: 'absolute',
						left: 0,
						right: 0,
						top: 945,
						textAlign: 'center',
						fontSize: 46,
						fontWeight: 600,
						letterSpacing: '-0.01em',
						color: COLORS.dim,
						translate: `0px ${interpolate(handle, [0, 1], [30, 0])}px`,
						opacity: interpolate(handle, [0, 0.4], [0, 1], CLAMP),
					}}
				>
					github.com/clovr1/bloop
				</div>

				<div style={{position: 'absolute', left: 0, right: 0, top: 1080, height: 140, display: 'flex', justifyContent: 'center'}}>
					{rings.map((start) => {
						const local = frame - start;
						if (local < 0 || local > PULSE_PERIOD) return null;
						const r = sp(frame, fps, start);
						return (
							<div
								key={start}
								style={{
									position: 'absolute',
									width: 820,
									height: 140,
									borderRadius: 70,
									border: `4px solid ${COLORS.orange}`,
									boxSizing: 'border-box',
									scale: `${interpolate(r, [0, 1], [1, 1.12])} ${interpolate(r, [0, 1], [1, 1.5])}`,
									opacity: interpolate(local, [0, PULSE_PERIOD], [0.55, 0], CLAMP),
								}}
							/>
						);
					})}
					<div
						style={{
							position: 'absolute',
							width: 820,
							height: 140,
							borderRadius: 70,
							backgroundColor: COLORS.orange,
							color: '#ffffff',
							display: 'flex',
							alignItems: 'center',
							justifyContent: 'center',
							gap: 22,
							fontSize: 52,
							fontWeight: 700,
							letterSpacing: '-0.02em',
							scale: String(interpolate(cta, [0, 1], [0.5, 1]) * pulse),
							opacity: interpolate(cta, [0, 0.3], [0, 1], CLAMP),
						}}
					>
						<svg width={48} height={48} viewBox="0 0 24 24" fill="none" stroke="#ffffff" strokeWidth={2.6} strokeLinecap="round" strokeLinejoin="round">
							<path d="M12 4v11M7 10.5l5 5 5-5M5 20h14" />
						</svg>
						Download free for Windows
					</div>
				</div>

				<div
					style={{
						position: 'absolute',
						left: 0,
						right: 0,
						top: 1262,
						textAlign: 'center',
						fontSize: 38,
						fontWeight: 600,
						color: COLORS.dim,
						opacity: interpolate(note, [0, 0.5], [0, 1], CLAMP),
						translate: `0px ${interpolate(note, [0, 1], [24, 0])}px`,
					}}
				>
					Windows 10 &amp; 11 · No account needed
				</div>
			</AbsoluteFill>

			<Sequence from={8} durationInFrames={30} name="SFX Logo">
				<Audio src={staticFile('sfx/bubble.wav')} volume={0.7} />
			</Sequence>
			<Sequence from={CTA_AT} durationInFrames={30} name="SFX Button">
				<Audio src={staticFile('sfx/play.wav')} volume={0.9} />
			</Sequence>
		</AbsoluteFill>
	);
};
