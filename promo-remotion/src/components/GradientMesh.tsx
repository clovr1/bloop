import React from 'react';
import {AbsoluteFill, useCurrentFrame, useVideoConfig} from 'remotion';
import {COLORS} from '../brand';

type Blob = {color: string; x: number; y: number; r: number; ax: number; ay: number; speed: number; phase: number};

// Four large, soft colour fields in Bloop's tones. They drift on slow sine paths,
// so the mesh is always alive but never jumps. Drawn with radial gradients only
// (no CSS blur filter), so every frame renders the same way in headless Chrome.
const BLOBS: Blob[] = [
	{color: COLORS.orange, x: 250, y: 520, r: 1000, ax: 90, ay: 70, speed: 0.55, phase: 0},
	{color: COLORS.violet, x: 860, y: 900, r: 1100, ax: 110, ay: 90, speed: 0.45, phase: 1.7},
	{color: COLORS.plum, x: 300, y: 1450, r: 1100, ax: 80, ay: 110, speed: 0.5, phase: 3.1},
	{color: COLORS.navy, x: 900, y: 1650, r: 1000, ax: 100, ay: 60, speed: 0.4, phase: 4.4},
];

const rgba = (hex: string, a: number) => {
	const n = parseInt(hex.slice(1), 16);
	return `rgba(${(n >> 16) & 255}, ${(n >> 8) & 255}, ${n & 255}, ${a})`;
};

type Props = {
	/** > 1 makes every blob larger and softer: used behind the glass card to fake a frosted blur. */
	softness?: number;
	/** Shifts the whole field, so a copy inside a smaller box lines up with the full-frame mesh. */
	offsetX?: number;
	offsetY?: number;
};

export const GradientMesh: React.FC<Props> = ({softness = 1, offsetX = 0, offsetY = 0}) => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();
	const t = frame / fps;

	return (
		<AbsoluteFill style={{backgroundColor: COLORS.ink, overflow: 'hidden'}}>
			{BLOBS.map((b, i) => {
				const r = b.r * softness;
				const x = b.x + Math.sin(t * b.speed * Math.PI + b.phase) * b.ax - offsetX;
				const y = b.y + Math.cos(t * b.speed * Math.PI * 0.8 + b.phase) * b.ay - offsetY;
				return (
					<div
						key={i}
						style={{
							position: 'absolute',
							left: x - r / 2,
							top: y - r / 2,
							width: r,
							height: r,
							background: `radial-gradient(circle at 50% 50%, ${rgba(b.color, 0.9)} 0%, ${rgba(b.color, 0.55)} 28%, ${rgba(b.color, 0.18)} 52%, ${rgba(b.color, 0)} 70%)`,
						}}
					/>
				);
			})}
		</AbsoluteFill>
	);
};
