/** Two synthesized sounds: a party horn and a distant firework. Deliberately quiet. */
let hiss: AudioBuffer | undefined;
function noise(c: BaseAudioContext) {
  if (hiss?.sampleRate === c.sampleRate) return hiss;
  hiss = c.createBuffer(1, c.sampleRate * 2, c.sampleRate);
  const d = hiss.getChannelData(0);
  for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
  return hiss;
}
function volume(c: BaseAudioContext, points: [number, number][]) {
  const v = c.createGain();
  v.gain.setValueAtTime(0.0001, 0);
  points.forEach(([at, much], i) => (i ? v.gain.exponentialRampToValueAtTime(Math.max(0.0001, much), at) : v.gain.setValueAtTime(Math.max(0.0001, much), at)));
  return v;
}
/** Party horn: a reed that slides up to pitch, rattles and drops off at the end. `long` is in seconds. */
export function toot(c: BaseAudioContext, at: number, long: number) {
  const out = volume(c, [[at, 0], [at + 0.03, 0.13], [at + long * 0.85, 0.1], [at + long + 0.05, 0]]);
  const body = new BiquadFilterNode(c, { type: 'lowpass', frequency: 2600, Q: 0.8 });
  const nose = new BiquadFilterNode(c, { type: 'peaking', frequency: 1150, Q: 2.2, gain: 12 });
  const rattle = new GainNode(c, { gain: 0.72 });
  const shake = new OscillatorNode(c, { type: 'triangle', frequency: 31 });
  shake.connect(new GainNode(c, { gain: 0.28 })).connect(rattle.gain);
  const reeds = [0, 9].map((detune) => {
    const o = new OscillatorNode(c, { type: 'sawtooth', detune });
    o.frequency.setValueAtTime(250, at);
    o.frequency.exponentialRampToValueAtTime(415, at + 0.07);
    o.frequency.setValueAtTime(415, at + long * 0.8);
    o.frequency.exponentialRampToValueAtTime(230, at + long + 0.05);
    o.connect(rattle);
    return o;
  });
  const breath = new AudioBufferSourceNode(c, { buffer: noise(c), loop: true });
  breath.connect(new BiquadFilterNode(c, { type: 'bandpass', frequency: 3200, Q: 0.7 })).connect(new GainNode(c, { gain: 0.16 })).connect(out);
  rattle.connect(nose).connect(body).connect(out).connect(c.destination);
  for (const s of [...reeds, shake, breath]) {
    s.start(at);
    s.stop(at + long + 0.1);
  }
}
export function bang(c: BaseAudioContext, at: number, crackles: boolean) {
  const thud = new AudioBufferSourceNode(c, { buffer: noise(c), playbackRate: 0.6 + Math.random() * 0.3 });
  const low = new BiquadFilterNode(c, { type: 'lowpass', frequency: 420 });
  low.frequency.setValueAtTime(900, at);
  low.frequency.exponentialRampToValueAtTime(90, at + 0.7);
  thud.connect(low).connect(volume(c, [[at, 0.0001], [at + 0.012, 0.3], [at + 1.1, 0]])).connect(c.destination);
  thud.start(at, Math.random());
  thud.stop(at + 1.2);
  if (crackles) for (let i = 0; i < 26; i++) {
    const t = at + 0.75 + Math.random() * 0.7;
    const s = new AudioBufferSourceNode(c, { buffer: noise(c) });
    s.connect(new BiquadFilterNode(c, { type: 'highpass', frequency: 2500 })).connect(volume(c, [[t, 0.05 * Math.random() + 0.01], [t + 0.035, 0]])).connect(c.destination);
    s.start(t, Math.random());
    s.stop(t + 0.05);
  }
}
