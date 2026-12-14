import React from 'react';
import {Audio} from '@remotion/media';
import {AbsoluteFill, Sequence, interpolate, staticFile, useCurrentFrame, useVideoConfig} from 'remotion';
import {CLAMP, COLORS, FONT, sp} from '../brand';

// Scene 4 (13–15.5 s): a fast orange wipe and three numbers that roll into place.
// Every figure comes from the Bloop README / CHANGELOG.

type Stat = {value: string; label: string; icon: React.ReactNode; delay: number};

const ICON_PROPS = {fill: 'none', stroke: COLORS.orange, strokeWidth: 2, strokeLinecap: 'round', strokeLinejoin: 'round'} as const;

const STATS: Stat[] = [
	{
		value: '2 MB',
		label: 'One small file. No installer.',
		delay: 14,
		icon: (
			<g {...ICON_PROPS}>
				<path d="M7 3h7l4 4v14H7z" />
				<path d="M14 3v4h4" />
			</g>
		),
	},
	{
		value: '~1%',
		label: 'of your CPU while it runs.',
		delay: 28,
		icon: (
			<g {...ICON_PROPS}>
				<rect x="7" y="7" width="10" height="10" rx="2" />
				<path d="M10 3v3M14 3v3M10 18v3M14 18v3M3 10h3M3 14h3M18 10h3M18 14h3" />
			</g>
		),
	},
	{
		value: '0',
		label: 'accounts. Zero tracking.',
		delay: 42,
		icon: (
			<g {...ICON_PROPS}>
				<path d="M12 3l7 3v6c0 4.4-3 7.6-7 9-4-1.4-7-4.6-7-9V6z" />
				<path d="M9 12l2.2 2.2L15.5 10" />
			</g>
		),
	},
];

const LINE_H = 150;

// Digits roll down a column into place; everything else rises in.
const RollingValue: React.FC<{value: string; p: number}> = ({value, p}) => (
	<div style={{display: 'flex', height: LINE_H, overflow: 'hidden', fontSize: 150, fontWeight: 700, lineHeight: `${LINE_H}px`, letterSpacing: '-0.04em'}}>
		{value.split('').map((ch, i) => {
			const digit = Number(ch);
			if (ch === ' ') return <span key={i} style={{width: 34}} />;
			if (Number.isNaN(digit)) {
				return (
					<span key={i} style={{display: 'inline-block', translate: `0px ${interpolate(p, [0, 1], [LINE_H, 0])}px`}}>
						{ch}
					</span>
				);
			}
			const column = Array.from({length: 20}, (_, n) => n % 10);
			const index = digit + 10 * (1 - p);
			// The final digit (hidden) sizes the slot, so "1" stays narrow; the column rolls over it.
			return (
				<span key={i} style={{position: 'relative', display: 'inline-block'}}>
					<span style={{visibility: 'hidden'}}>{ch}</span>
					<span
						style={{
							position: 'absolute',
							left: '50%',
							top: 0,
							display: 'flex',
							flexDirection: 'column',
							alignItems: 'center',
							translate: `-50% ${-index * LINE_H}px`,
						}}
					>
						{column.map((d, n) => (
							<span key={n} style={{height: LINE_H}}>
								{d}
							</span>
						))}
					</span>
				</span>
			);
		})}
	</div>
);

export const SceneHighlight: React.FC = () => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();

	const wipe = sp(frame, fps, 0);
	const title = sp(frame, fps, 6);

	return (
		<AbsoluteFill style={{backgroundColor: COLORS.desk, fontFamily: FONT, overflow: 'hidden'}}>
			<AbsoluteFill
				style={{
					backgroundColor: COLORS.orange,
					clipPath: `circle(${Math.max(0, interpolate(wipe, [0, 1], [0, 1200]))}px at 540px 960px)`,
				}}
			>
				<div
					style={{
						position: 'absolute',
						left: 90,
						right: 120,
						top: 400,
						fontSize: 92,
						fontWeight: 700,
						letterSpacing: '-0.04em',
						color: COLORS.ink,
						translate: `0px ${interpolate(title, [0, 1], [70, 0])}px`,
						opacity: interpolate(title, [0, 0.4], [0, 1], CLAMP),
					}}
				>
					Light by design.
				</div>

				{STATS.map((s, i) => {
					const p = sp(frame, fps, s.delay);
					return (
						<div
							key={s.value}
							style={{
								position: 'absolute',
								left: 90,
								right: 120,
								top: 610 + i * 270,
								display: 'flex',
								alignItems: 'center',
								gap: 44,
								color: COLORS.ink,
								translate: `${interpolate(p, [0, 1], [160, 0])}px 0px`,
								opacity: interpolate(p, [0, 0.3], [0, 1], CLAMP),
							}}
						>
							<div
								style={{
									width: 132,
									height: 132,
									flex: 'none',
									borderRadius: 66,
									backgroundColor: COLORS.ink,
									display: 'flex',
									alignItems: 'center',
									justifyContent: 'center',
									scale: String(interpolate(p, [0, 1], [0.3, 1])),
									rotate: `${interpolate(p, [0, 1], [-40, 0])}deg`,
								}}
							>
								<svg width={70} height={70} viewBox="0 0 24 24">
									{s.icon}
								</svg>
							</div>
							<div>
								<RollingValue value={s.value} p={p} />
								<div style={{fontSize: 44, fontWeight: 600, opacity: 0.78, marginTop: 4}}>{s.label}</div>
							</div>
						</div>
					);
				})}
			</AbsoluteFill>

			{STATS.map((s) => (
				<Sequence key={s.value} from={s.delay} durationInFrames={30} name={`SFX ${s.value}`}>
					<Audio src={staticFile('sfx/bubble.wav')} volume={0.5} />
				</Sequence>
			))}
		</AbsoluteFill>
	);
};
