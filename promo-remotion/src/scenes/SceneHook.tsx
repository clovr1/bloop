import React from 'react';
import {Audio} from '@remotion/media';
import {AbsoluteFill, Sequence, interpolate, staticFile, useCurrentFrame, useVideoConfig} from 'remotion';
import {CLAMP, COLORS, FONT, sp} from '../brand';

// Scene 1 (0–3 s): the problem. Pop-ups land all over the screen while big words slam in,
// then everything is sucked into one black pill: the seed of Bloop.

type Toast = {x: number; y: number; rot: number; fromX: number; fromY: number; delay: number; accent: string};

// Abstract pop-ups (no real app names or logos), flying in from the edges.
const TOASTS: Toast[] = [
	{x: 70, y: 250, rot: -4, fromX: -500, fromY: -200, delay: 0, accent: COLORS.blue},
	{x: 600, y: 380, rot: 5, fromX: 700, fromY: -300, delay: 6, accent: COLORS.green},
	{x: 560, y: 560, rot: -6, fromX: 800, fromY: 0, delay: 12, accent: COLORS.orange},
	{x: 620, y: 1390, rot: -3, fromX: 700, fromY: 300, delay: 18, accent: '#bf5af2'},
	{x: 60, y: 1500, rot: 4, fromX: -600, fromY: 300, delay: 24, accent: COLORS.grey},
	{x: 640, y: 1600, rot: 3, fromX: 600, fromY: 500, delay: 30, accent: '#ffd60a'},
];

type Word = {text: string; top: number; size: number; color: string; delay: number};

const WORDS: Word[] = [
	{text: 'Pop-ups.', top: 690, size: 150, color: COLORS.cream, delay: 6},
	{text: 'Pings.', top: 850, size: 150, color: COLORS.cream, delay: 22},
	{text: 'Flyouts.', top: 1010, size: 150, color: COLORS.cream, delay: 38},
	{text: 'Everywhere.', top: 1180, size: 140, color: COLORS.orange, delay: 60},
];

const CENTER = {x: 540, y: 960};
const COLLAPSE_AT = 132;
const PILL_AT = 138;
export const HOOK_PILL = {w: 460, h: 130};

export const SceneHook: React.FC = () => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();

	// Everything collapses toward the centre at the end of the scene.
	const collapse = sp(frame, fps, COLLAPSE_AT);
	const pill = sp(frame, fps, PILL_AT);

	return (
		<AbsoluteFill style={{backgroundColor: COLORS.ink, overflow: 'hidden', fontFamily: FONT}}>
			{/* faint dot grid, like the desktop on Bloop's website */}
			<AbsoluteFill
				style={{
					backgroundImage: `radial-gradient(${COLORS.line} 1.6px, transparent 1.6px)`,
					backgroundSize: '36px 36px',
					opacity: interpolate(collapse, [0, 1], [0.7, 0], CLAMP),
				}}
			/>

			{TOASTS.map((t, i) => {
				const p = sp(frame, fps, t.delay);
				const w = 400;
				const h = 104;
				const cx = t.x + w / 2;
				const cy = t.y + h / 2;
				const pullX = (CENTER.x - cx) * collapse;
				const pullY = (CENTER.y - cy) * collapse;
				return (
					<div
						key={i}
						style={{
							position: 'absolute',
							left: t.x,
							top: t.y,
							width: w,
							height: h,
							borderRadius: 28,
							backgroundColor: COLORS.inkSoft,
							border: `2px solid ${COLORS.line}`,
							display: 'flex',
							alignItems: 'center',
							gap: 20,
							padding: '0 24px',
							boxSizing: 'border-box',
							translate: `${interpolate(p, [0, 1], [t.fromX, 0]) + pullX}px ${interpolate(p, [0, 1], [t.fromY, 0]) + pullY}px`,
							rotate: `${interpolate(p, [0, 1], [t.rot * 4, t.rot])}deg`,
							scale: String(interpolate(collapse, [0, 1], [1, 0.08])),
							opacity: interpolate(p, [0, 0.4], [0, 0.9], CLAMP) * interpolate(collapse, [0.5, 1], [1, 0], CLAMP),
						}}
					>
						<div style={{width: 56, height: 56, borderRadius: 16, backgroundColor: t.accent, flex: 'none'}} />
						<div style={{display: 'flex', flexDirection: 'column', gap: 12, flex: 1}}>
							<div style={{height: 14, width: '55%', borderRadius: 7, backgroundColor: '#4a4a52'}} />
							<div style={{height: 12, width: '85%', borderRadius: 6, backgroundColor: COLORS.line}} />
						</div>
					</div>
				);
			})}

			{WORDS.map((w) => {
				const p = sp(frame, fps, w.delay);
				const cy = w.top + w.size / 2;
				return (
					<div
						key={w.text}
						style={{
							position: 'absolute',
							left: 90,
							right: 90,
							top: w.top,
							fontSize: w.size,
							fontWeight: 700,
							lineHeight: 1,
							letterSpacing: '-0.045em',
							color: w.color,
							transformOrigin: '0% 50%',
							translate: `${(CENTER.x - 300) * collapse}px ${interpolate(p, [0, 1], [130, 0]) + (CENTER.y - cy) * collapse}px`,
							scale: `${interpolate(p, [0, 1], [1.35, 1]) * interpolate(collapse, [0, 1], [1, 0.15])} ${interpolate(p, [0, 1], [1.35, 1]) * interpolate(collapse, [0, 1], [1, 0.05])}`,
							rotate: `${interpolate(p, [0, 1], [-6, 0])}deg`,
							filter: `blur(${interpolate(p, [0, 1], [14, 0], CLAMP)}px)`,
							opacity: interpolate(p, [0, 0.35], [0, 1], CLAMP) * interpolate(collapse, [0.4, 0.9], [1, 0], CLAMP),
						}}
					>
						{w.text}
					</div>
				);
			})}

			{/* the pill everything collapses into; Scene 2 picks it up at exactly this size */}
			<div
				style={{
					position: 'absolute',
					left: CENTER.x - interpolate(pill, [0, 1], [HOOK_PILL.h, HOOK_PILL.w]) / 2,
					top: CENTER.y - HOOK_PILL.h / 2,
					width: interpolate(pill, [0, 1], [HOOK_PILL.h, HOOK_PILL.w]),
					height: HOOK_PILL.h,
					borderRadius: HOOK_PILL.h / 2,
					backgroundColor: COLORS.island,
					boxShadow: `0 0 0 2px ${COLORS.line}`,
					scale: String(interpolate(pill, [0, 0.4], [0, 1], CLAMP)),
				}}
			/>

			{WORDS.slice(0, 3).map((w) => (
				<Sequence key={w.text} from={w.delay} durationInFrames={30} name={`SFX ${w.text}`}>
					<Audio src={staticFile('sfx/bubble.wav')} volume={0.55} />
				</Sequence>
			))}
			<Sequence from={WORDS[3].delay} durationInFrames={30} name="SFX Everywhere">
				<Audio src={staticFile('sfx/skip.wav')} volume={0.8} />
			</Sequence>
			<Sequence from={PILL_AT} durationInFrames={40} name="SFX Pill">
				<Audio src={staticFile('sfx/play.wav')} volume={0.9} />
			</Sequence>
		</AbsoluteFill>
	);
};
