import React from 'react';
import {Audio} from '@remotion/media';
import {AbsoluteFill, Img, Sequence, interpolate, staticFile, useCurrentFrame, useVideoConfig} from 'remotion';
import {CLAMP, COLORS, FONT, sp} from '../brand';
import type {Still} from './data';

export const W = 1920;
export const H = 1080;

const rgba = (hex: string, a: number) => {
	const n = parseInt(hex.slice(1), 16);
	return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, ${a})`;
};

// Soft colour fields in Bloop's tones, drawn with radial gradients only (no CSS blur).
export const Background: React.FC = () => {
	const frame = useCurrentFrame();
	const t = frame / 30;
	const blobs = [
		{c: COLORS.orange, x: 260, y: 300, r: 900, a: 0.5, s: 0.5, p: 0},
		{c: COLORS.violet, x: 1500, y: 800, r: 1000, a: 0.55, s: 0.4, p: 1.7},
		{c: COLORS.plum, x: 400, y: 1000, r: 900, a: 0.55, s: 0.45, p: 3.1},
		{c: COLORS.navy, x: 1600, y: 150, r: 900, a: 0.5, s: 0.35, p: 4.4},
	];
	return (
		<AbsoluteFill style={{backgroundColor: COLORS.ink, overflow: 'hidden'}}>
			{blobs.map((b, i) => {
				const x = b.x + Math.sin(t * b.s * Math.PI + b.p) * 90;
				const y = b.y + Math.cos(t * b.s * Math.PI * 0.8 + b.p) * 70;
				return (
					<div
						key={i}
						style={{
							position: 'absolute',
							left: x - b.r,
							top: y - b.r,
							width: b.r * 2,
							height: b.r * 2,
							background: `radial-gradient(circle at center, ${rgba(b.c, b.a)} 0%, ${rgba(b.c, 0)} 65%)`,
						}}
					/>
				);
			})}
		</AbsoluteFill>
	);
};

/** Fades a scene in and out so the shared background stays continuous. */
export const SceneFade: React.FC<{children: React.ReactNode}> = ({children}) => {
	const frame = useCurrentFrame();
	const {durationInFrames} = useVideoConfig();
	const o = interpolate(frame, [0, 8, durationInFrames - 8, durationInFrames], [0, 1, 1, 0], CLAMP);
	return <AbsoluteFill style={{opacity: o, fontFamily: FONT}}>{children}</AbsoluteFill>;
};

export const Sfx: React.FC<{at: number; name: string; volume?: number}> = ({at, name, volume = 0.6}) => (
	<Sequence from={at} durationInFrames={90}>
		<Audio src={staticFile(`sfx/${name}.wav`)} volume={volume} />
	</Sequence>
);

type StepProps = {n: number; title: string; lines: string[]; delay?: number; width?: number};

// Left-hand column: step badge, title, short lines that arrive one after another.
export const StepText: React.FC<StepProps> = ({n, title, lines, delay = 6, width = 760}) => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();
	const badge = sp(frame, fps, delay);
	const head = sp(frame, fps, delay + 6);
	return (
		<div style={{position: 'absolute', left: 120, top: 300, width}}>
			<div style={{display: 'flex', alignItems: 'center', gap: 20, opacity: badge, translate: `0 ${(1 - badge) * 20}px`}}>
				<div
					style={{
						width: 64,
						height: 64,
						borderRadius: 32,
						backgroundColor: COLORS.orange,
						color: COLORS.ink,
						fontWeight: 700,
						fontSize: 36,
						display: 'flex',
						alignItems: 'center',
						justifyContent: 'center',
					}}
				>
					{n}
				</div>
				<div style={{color: COLORS.dimDark, fontSize: 28, fontWeight: 600, letterSpacing: 4}}>STEP {n} OF 5</div>
			</div>
			<div
				style={{
					marginTop: 28,
					color: COLORS.cream,
					fontSize: 84,
					fontWeight: 700,
					lineHeight: 1.05,
					opacity: head,
					translate: `0 ${(1 - head) * 30}px`,
				}}
			>
				{title}
			</div>
			<div style={{marginTop: 36}}>
				{lines.map((l, i) => {
					const p = sp(frame, fps, delay + 22 + i * 14);
					return (
						<div
							key={i}
							style={{
								color: COLORS.cream2,
								fontSize: 38,
								lineHeight: 1.4,
								marginBottom: 10,
								opacity: p,
								translate: `0 ${(1 - p) * 24}px`,
							}}
						>
							{l}
						</div>
					);
				})}
			</div>
		</div>
	);
};

export const Keycap: React.FC<{label: string; down?: number; size?: number; wide?: boolean}> = ({label, down = 0, size = 64, wide}) => (
	<div
		style={{
			minWidth: wide ? size * 2.6 : size * 1.5,
			height: size,
			padding: '0 22px',
			boxSizing: 'border-box',
			borderRadius: size * 0.22,
			backgroundColor: down > 0.5 ? COLORS.orange : COLORS.cream,
			color: COLORS.ink,
			fontWeight: 700,
			fontSize: size * 0.42,
			display: 'flex',
			alignItems: 'center',
			justifyContent: 'center',
			boxShadow: `0 ${6 - down * 5}px 0 ${down > 0.5 ? '#b8390f' : '#b9b09a'}`,
			translate: `0 ${down * 5}px`,
		}}
	>
		{label}
	</div>
);

export const KeyRow: React.FC<{keys: string[]; down?: number; size?: number}> = ({keys, down = 0, size = 64}) => (
	<div style={{display: 'flex', alignItems: 'center', gap: 14}}>
		{keys.map((k, i) => (
			<React.Fragment key={k}>
				{i > 0 && <div style={{color: COLORS.dimDark, fontSize: size * 0.5, fontWeight: 600}}>+</div>}
				<Keycap label={k} down={down} size={size} wide={k === 'Space'} />
			</React.Fragment>
		))}
	</div>
);

export type Layer = {still: Still; from: number};

/** A stack of settings-card stills. Each later layer fades in over the one before it. */
export const PanelStack: React.FC<{layers: Layer[]; left: number; top: number; width: number; enter?: number}> = ({layers, left, top, width, enter = 0}) => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();
	const p = sp(frame, fps, enter);
	return (
		<div style={{position: 'absolute', left, top, width, opacity: interpolate(p, [0, 0.4], [0, 1], CLAMP), scale: String(0.92 + 0.08 * p), transformOrigin: 'center'}}>
			{layers.map((l, i) => {
				const o = i === 0 ? 1 : interpolate(frame, [l.from, l.from + 5], [0, 1], CLAMP);
				return (
					<Img
						key={i}
						src={staticFile(l.still.src)}
						style={{position: 'absolute', left: 0, top: 0, width, height: (width * l.still.size[1]) / l.still.size[0], opacity: o}}
					/>
				);
			})}
		</div>
	);
};

export const stillHeight = (s: Still, width: number) => (width * s.size[1]) / s.size[0];
