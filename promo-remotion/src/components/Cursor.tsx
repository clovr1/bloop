import React from 'react';
import {interpolate} from 'remotion';
import {CLAMP, COLORS, sp} from '../brand';

export type CursorKey = {frame: number; x: number; y: number};

type Props = {
	frame: number;
	fps: number;
	/** Positions the cursor springs between. The first key is where it enters from. */
	path: CursorKey[];
	/** Frames at which the cursor taps (press + ripple). */
	taps: number[];
	appearAt: number;
	hideAt: number;
};

// A pointer that springs from point to point and taps with a soft press and a ripple.
export const Cursor: React.FC<Props> = ({frame, fps, path, taps, appearAt, hideAt}) => {
	const positionAt = (f: number) => {
		let px = path[0].x;
		let py = path[0].y;
		for (let i = 1; i < path.length; i++) {
			const p = sp(f, fps, path[i].frame);
			px += (path[i].x - path[i - 1].x) * p;
			py += (path[i].y - path[i - 1].y) * p;
		}
		return {x: px, y: py};
	};
	const {x, y} = positionAt(frame);

	const opacity =
		interpolate(frame, [appearAt, appearAt + 10], [0, 1], CLAMP) *
		interpolate(frame, [hideAt, hideAt + 10], [1, 0], CLAMP);

	let press = 1;
	for (const t of taps) {
		press -= interpolate(frame, [t - 4, t, t + 10], [0, 0.18, 0], CLAMP);
	}

	return (
		<>
			{taps.map((t) => {
				const local = frame - t;
				if (local < 0 || local > 40) return null;
				const grow = sp(frame, fps, t);
				// The ripple stays where the tap happened, even when the pointer moves on.
				const at = positionAt(t);
				return (
					<div
						key={t}
						style={{
							position: 'absolute',
							left: at.x - 60,
							top: at.y - 60,
							width: 120,
							height: 120,
							borderRadius: '50%',
							border: `4px solid ${COLORS.orange}`,
							scale: interpolate(grow, [0, 1], [0.2, 1.25]),
							opacity: interpolate(local, [0, 6, 40], [0, 0.95, 0], CLAMP),
						}}
					/>
				);
			})}
			<svg
				width={64}
				height={64}
				viewBox="0 0 24 24"
				style={{
					position: 'absolute',
					left: x - 8,
					top: y - 6,
					opacity,
					scale: String(press),
					transformOrigin: '8px 6px',
					overflow: 'visible',
				}}
			>
				<path
					d="M5 3 L5 19.5 L9.4 15.4 L12.3 21.6 L15.1 20.3 L12.3 14.3 L18.4 14.1 Z"
					fill="#ffffff"
					stroke={COLORS.ink}
					strokeWidth={1.4}
					strokeLinejoin="round"
				/>
			</svg>
		</>
	);
};
