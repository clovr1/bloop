import React from 'react';
import {Composition} from 'remotion';
import {MainPromo} from './MainPromo';
import {AskTutorial, TOTAL} from './tutorial/AskTutorial';

export const RemotionRoot: React.FC = () => {
	return (
		<>
		<Composition
			id="BloopPromo"
			component={MainPromo}
			durationInFrames={1080}
			fps={60}
			width={1080}
			height={1920}
		/>
		<Composition id="AskTutorial" component={AskTutorial} durationInFrames={TOTAL} fps={30} width={1920} height={1080} />
		</>
	);
};
