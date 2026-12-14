import React from 'react';
import {Audio} from '@remotion/media';
import {AbsoluteFill, Sequence, interpolate, staticFile, useCurrentFrame, useVideoConfig} from 'remotion';
import {CLAMP, COLORS, FONT, sp} from '../brand';
import {BloopLogo, PillRect} from '../components/BloopLogo';
import {GradientMesh} from '../components/GradientMesh';
import {HOOK_PILL} from './SceneHook';

// Scene 2 (3–6 s): the black pill from the hook morphs into the Bloop icon
// (tile grows, the sun rises, the pill lets go of its drop), then the name and tagline
// land on a glass card over a drifting gradient mesh.

const LOGO_SIZE = 300;
const UNIT = LOGO_SIZE / 512;
const LOGO_LEFT = 540 - LOGO_SIZE / 2;
const LOGO_TOP = 630;
const LOGO_START_OFFSET = 960 - (LOGO_TOP + LOGO_SIZE / 2); // icon starts centred on the hook's pill

// The hook's pill, expressed in the icon's 512-unit box while the icon sits at its start offset.
const PILL_FROM: PillRect = {
	x: 256 - HOOK_PILL.w / UNIT / 2,
	y: 256 - HOOK_PILL.h / UNIT / 2,
	w: HOOK_PILL.w / UNIT,
	h: HOOK_PILL.h / UNIT,
};

const GLASS = {x: 130, y: 560, w: 820, h: 800};
const NAME = 'Bloop';
const TAGLINE = ['A', 'dynamic', 'island', 'for', 'your', 'Windows', 'desktop.'];
const EXIT_AT = 150;

export const SceneReveal: React.FC = () => {
	const frame = useCurrentFrame();
	const {fps} = useVideoConfig();

	const morph = sp(frame, fps, 6);
	const tile = sp(frame, fps, 14);
	const sun = sp(frame, fps, 28);
	const rise = sp(frame, fps, 56);
	const glass = sp(frame, fps, 60);
	const exit = sp(frame, fps, EXIT_AT);

	// Exit: the camera pushes into the pill, which becomes the island of the next scene.
	const pushScale = interpolate(exit, [0, 1], [1, 3.2]);
	const pushOpacity = interpolate(exit, [0.25, 0.9], [1, 0], CLAMP);

	return (
		<AbsoluteFill style={{backgroundColor: COLORS.ink, overflow: 'hidden', fontFamily: FONT}}>
			<AbsoluteFill style={{opacity: interpolate(frame, [0, 45], [0, 1], CLAMP) * interpolate(exit, [0, 1], [1, 0.0], CLAMP)}}>
				<GradientMesh />
			</AbsoluteFill>

			<AbsoluteFill
				style={{
					scale: String(pushScale),
					transformOrigin: '510px 812px',
					opacity: pushOpacity,
				}}
			>
				{/* Glassmorphism card. Inside it, a softer and brighter copy of the mesh, lined up with
				    the one behind, stands in for backdrop blur (backdrop-filter does not render reliably
				    in headless Chrome). */}
				<div
					style={{
						position: 'absolute',
						left: GLASS.x,
						top: GLASS.y,
						width: GLASS.w,
						height: GLASS.h,
						borderRadius: 64,
						overflow: 'hidden',
						border: '2px solid rgba(244, 238, 225, 0.30)',
						boxSizing: 'border-box',
						opacity: interpolate(glass, [0, 0.5], [0, 1], CLAMP),
						scale: String(interpolate(glass, [0, 1], [0.86, 1])),
						translate: `0px ${interpolate(glass, [0, 1], [60, 0])}px`,
					}}
				>
					<GradientMesh softness={1.6} offsetX={GLASS.x} offsetY={GLASS.y} />
					<div
						style={{
							position: 'absolute',
							inset: 0,
							background: 'linear-gradient(160deg, rgba(244, 238, 225, 0.22) 0%, rgba(244, 238, 225, 0.08) 45%, rgba(244, 238, 225, 0.04) 100%)',
							boxShadow: 'inset 0 2px 0 rgba(255, 255, 255, 0.35)',
							borderRadius: 64,
						}}
					/>
				</div>

				<div
					style={{
						position: 'absolute',
						left: LOGO_LEFT,
						top: LOGO_TOP,
						width: LOGO_SIZE,
						height: LOGO_SIZE,
						translate: `0px ${interpolate(rise, [0, 1], [LOGO_START_OFFSET, 0])}px`,
					}}
				>
					<BloopLogo id="reveal" size={LOGO_SIZE} tile={tile} sun={sun} morph={morph} pillFrom={PILL_FROM} />
				</div>

				<div
					style={{
						position: 'absolute',
						left: 0,
						right: 0,
						top: 950,
						display: 'flex',
						justifyContent: 'center',
						fontSize: 190,
						fontWeight: 700,
						letterSpacing: '-0.04em',
						lineHeight: 1,
						color: COLORS.cream,
					}}
				>
					{NAME.split('').map((ch, i) => {
						const p = sp(frame, fps, 70 + i * 4);
						return (
							<span
								key={i}
								style={{
									display: 'inline-block',
									translate: `0px ${interpolate(p, [0, 1], [90, 0])}px`,
									scale: String(interpolate(p, [0, 1], [0.6, 1])),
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
						left: 190,
						right: 190,
						top: 1175,
						display: 'flex',
						flexWrap: 'wrap',
						justifyContent: 'center',
						columnGap: 14,
						rowGap: 4,
						fontSize: 48,
						fontWeight: 600,
						lineHeight: 1.25,
						color: 'rgba(244, 238, 225, 0.88)',
						textAlign: 'center',
					}}
				>
					{TAGLINE.map((word, i) => {
						const p = sp(frame, fps, 96 + i * 3);
						return (
							<span
								key={i}
								style={{
									display: 'inline-block',
									color: word === 'Windows' || word === 'desktop.' ? COLORS.orange : undefined,
									translate: `0px ${interpolate(p, [0, 1], [40, 0])}px`,
									opacity: interpolate(p, [0, 0.5], [0, 1], CLAMP),
								}}
							>
								{word}
							</span>
						);
					})}
				</div>
			</AbsoluteFill>

			<Sequence from={40} durationInFrames={30} name="SFX Drop">
				<Audio src={staticFile('sfx/bubble.wav')} volume={0.8} />
			</Sequence>
			<Sequence from={70} durationInFrames={40} name="SFX Name">
				<Audio src={staticFile('sfx/status_bluetooth_on.wav')} volume={0.55} />
			</Sequence>
		</AbsoluteFill>
	);
};
