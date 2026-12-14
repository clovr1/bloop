// Click targets inside the settings-card stills made by `cargo run --bin tutorialassets`.
// Sizes are pixels of the PNG; targets are fractions of the image (x, y).
export type Still = {src: string; size: [number, number]};

export const STILLS = {
	onOff: {src: 'panel/panel_on_off.png', size: [672, 928]},
	onOn: {src: 'panel/panel_on_on.png', size: [672, 928]},
	keyNotset: {src: 'panel/panel_key_notset.png', size: [672, 424]},
	keyChecking: {src: 'panel/panel_key_checking.png', size: [672, 508]},
	keyActive: {src: 'panel/panel_key_active.png', size: [672, 508]},
	scIdle: {src: 'panel/panel_sc_idle.png', size: [672, 928]},
	scWait: {src: 'panel/panel_sc_wait.png', size: [672, 960]},
	scDone: {src: 'panel/panel_sc_done.png', size: [672, 960]},
} satisfies Record<string, Still>;

export const TARGETS = {
	onOffSwitch: [0.5, 0.1638],
	keyNotsetUse: [0.3185, 0.6274],
	keyActiveCheck: [0.7534, 0.5236],
	scIdleChange: [0.2574, 0.6616],
} as const;

// Frames of the island sequences (30 fps, 940 x 524 px, island scale 2).
export const ASK = {frames: 240, startAt: 15, answerAt: 105, copiedAt: 190, imgW: 940, imgH: 524, answerCenter: [470, 100]} as const;
export const HISTORY = {frames: 180, clearAt: 110, imgW: 940, imgH: 524, clearButton: [777, 87], hover: [470, 56]} as const;

export const pad = (n: number) => String(Math.max(0, Math.floor(n))).padStart(4, '0');
