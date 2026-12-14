import React from 'react';
import {interpolate} from 'remotion';
import {CLAMP, COLORS} from '../brand';

// The Bloop app icon (assets/app.png), redrawn as vectors in a 512 x 512 box so every
// part can move: the cream tile, the orange sun behind, the black pill that lets go of a drop.
export const LOGO_PATH =
	'M 128 253 L 262 253 C 300 253 318 272 340 272 C 360 272 372 243 405 243 ' +
	'C 430 243 443 256 443 280 L 443 333 C 443 357 430 368 405 368 ' +
	'C 372 368 360 340 340 340 C 318 340 300 370 262 370 L 128 370 ' +
	'C 96 370 70 344 70 311.5 C 70 279 96 253 128 253 Z';

export type PillRect = {x: number; y: number; w: number; h: number};

// Where the pill body sits in the finished icon.
export const PILL_BODY: PillRect = {x: 70, y: 253, w: 270, h: 117};

type Props = {
	size: number;
	/** 0 → 1: the tile grows in. */
	tile?: number;
	/** 0 → 1: the sun rises from behind the pill. */
	sun?: number;
	/** 0 → 1: the plain pill turns into the icon's pill-and-drop. */
	morph?: number;
	/** Where the plain pill starts, in icon units (512 box). */
	pillFrom?: PillRect;
	id: string;
};

export const BloopLogo: React.FC<Props> = ({size, tile = 1, sun = 1, morph = 1, pillFrom = PILL_BODY, id}) => {
	const lerp = (a: number, b: number) => a + (b - a) * morph;
	const rect = {
		x: lerp(pillFrom.x, PILL_BODY.x),
		y: lerp(pillFrom.y, PILL_BODY.y),
		w: lerp(pillFrom.w, PILL_BODY.w),
		h: lerp(pillFrom.h, PILL_BODY.h),
	};
	const dropIn = interpolate(morph, [0.55, 1], [0, 1], CLAMP);

	return (
		<svg width={size} height={size} viewBox="0 0 512 512" style={{overflow: 'visible'}}>
			<defs>
				<clipPath id={`${id}-sun`}>
					<rect x={15} y={-200} width={482} height={511} />
				</clipPath>
			</defs>
			<g style={{scale: String(Math.max(tile, 0)), transformOrigin: '256px 256px'}}>
				<rect x={15} y={15} width={482} height={482} rx={112} fill={COLORS.cream} />
			</g>
			<g clipPath={`url(#${id}-sun)`}>
				<circle cx={205} cy={200 + (1 - sun) * 230} r={103} fill={COLORS.orange} />
			</g>
			<rect
				x={rect.x}
				y={rect.y}
				width={Math.max(rect.w, 0)}
				height={Math.max(rect.h, 0)}
				rx={Math.max(rect.h, 0) / 2}
				fill={COLORS.ink}
			/>
			<path
				d={LOGO_PATH}
				fill={COLORS.ink}
				opacity={dropIn}
				style={{scale: `${interpolate(dropIn, [0, 1], [0.82, 1])} 1`, transformOrigin: '70px 311px'}}
			/>
		</svg>
	);
};
