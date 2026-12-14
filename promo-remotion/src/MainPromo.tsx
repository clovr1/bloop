import React from 'react';
import {AbsoluteFill, Sequence, useVideoConfig} from 'remotion';
import {COLORS} from './brand';
import {SceneHighlight} from './scenes/SceneHighlight';
import {SceneHook} from './scenes/SceneHook';
import {SceneOutro} from './scenes/SceneOutro';
import {SceneReveal} from './scenes/SceneReveal';
import {SceneShowcase} from './scenes/SceneShowcase';

// 18 s at 60 fps, 1080 x 1920. Each scene is its own component on its own <Sequence>.
export const MainPromo: React.FC = () => {
	const {fps} = useVideoConfig();

	return (
		<AbsoluteFill style={{backgroundColor: COLORS.ink}}>
			<Sequence name="1 Hook" durationInFrames={3 * fps}>
				<SceneHook />
			</Sequence>
			<Sequence name="2 Brand reveal" from={3 * fps} durationInFrames={3 * fps}>
				<SceneReveal />
			</Sequence>
			<Sequence name="3 Feature showcase" from={6 * fps} durationInFrames={7 * fps}>
				<SceneShowcase />
			</Sequence>
			<Sequence name="4 Value highlight" from={13 * fps} durationInFrames={2.5 * fps}>
				<SceneHighlight />
			</Sequence>
			<Sequence name="5 Outro and CTA" from={15.5 * fps} durationInFrames={2.5 * fps}>
				<SceneOutro />
			</Sequence>
		</AbsoluteFill>
	);
};
