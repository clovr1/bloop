import {loadFont} from '@remotion/fonts';
import {spring, staticFile} from 'remotion';

// Brand palette taken from the Bloop repo (docs/index.html, docs/img/*, assets/app.png).
export const COLORS = {
	cream: '#f4eee1',
	cream2: '#ebe4d3',
	ink: '#121214',
	inkSoft: '#1b1b1f',
	line: '#2d2d33',
	dim: '#5d5a52',
	dimDark: '#a9a597',
	orange: '#ff5c28',
	island: '#000000',
	grey: '#8e8e93',
	green: '#30d158',
	blue: '#0a84ff',
	// Soft background tones seen behind the island in the app screenshots.
	plum: '#6b2a4a',
	violet: '#5a3fc0',
	navy: '#25306b',
	desk: '#1a1a1f',
} as const;

export const FONT = 'Inter, system-ui, -apple-system, "Segoe UI", sans-serif';

// Inter ships with the Bloop repo (assets/, SIL Open Font License).
// loadFont() holds the render with delayRender() until each file is ready.
loadFont({family: 'Inter', url: staticFile('fonts/Inter-Regular.ttf'), weight: '400'});
loadFont({family: 'Inter', url: staticFile('fonts/Inter-Semibold.ttf'), weight: '600'});
loadFont({family: 'Inter', url: staticFile('fonts/Inter-Bold.ttf'), weight: '700'});

// The one organic curve used for every move in the film.
export const SPRING_CONFIG = {damping: 14, stiffness: 120, mass: 1} as const;

/** Spring progress (0 → 1, with a little natural overshoot) that starts at `delay` frames. */
export const sp = (frame: number, fps: number, delay = 0): number =>
	spring({frame: frame - delay, fps, config: SPRING_CONFIG});

export const CLAMP = {extrapolateLeft: 'clamp', extrapolateRight: 'clamp'} as const;
