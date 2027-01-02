(() => {
  // client/src/car/engine-processor.ts
  var engineProcessor = () => {
    const REDLINE = 6800;
    const SPAN = 0.13;
    const NEAR = 0.05;
    const createBank = (runs) => {
      const marks = runs.map((run) => Float64Array.from(run, (time) => time * sampleRate));
      const speeds = marks.map((run) => Array.from(run.subarray(1), (mark, i) => 120 * sampleRate / (mark - run[i])));
      const spots = speeds.flatMap((run, line) => run.map((_, cycle) => ({ line, cycle })));
      let last = null;
      return {
        marks,
        pick(rpm, cycles) {
          const rated = spots.filter(({ line, cycle }) => cycle + cycles <= speeds[line].length).map((spot) => ({ spot, miss: Math.abs(speeds[spot.line][spot.cycle + (cycles >> 1)] / rpm - 1) }));
          const best = rated.reduce((least, { miss }) => Math.min(least, miss), Infinity);
          const fit = rated.filter(({ spot, miss }) => miss <= best + NEAR && spot !== last);
          last = fit.length ? fit[Math.floor(Math.random() * fit.length)].spot : rated[0].spot;
          return last;
        }
      };
    };
    class CarEngine extends AudioWorkletProcessor {
      static get parameterDescriptors() {
        return [{ name: "rpm", defaultValue: 900 }, { name: "load", defaultValue: 0 }].map((entry) => ({ ...entry, automationRate: "k-rate" }));
      }
      constructor() {
        super();
        this.grains = [];
        this.phase = 0;
        this.next = 0;
        this.port.onmessage = ({ data }) => {
          if (!data) return this.done = true;
          this.samples = data.samples;
          this.banks = data.banks.map(createBank);
        };
      }
      sow(rpm) {
        const half = Math.max(1, Math.round(SPAN * (0.8 + 0.4 * Math.random()) * rpm / 120));
        this.grains.push({ from: this.next, half, spots: this.banks.map((bank) => bank.pick(rpm, half * 2)) });
        this.next += half;
      }
      read(bank, { line, cycle }, phase) {
        const marks = this.banks[bank].marks[line];
        const whole = Math.floor(phase);
        const start = marks[cycle + whole];
        const place = start + (marks[cycle + whole + 1] - start) * (phase - whole);
        const index = Math.floor(place);
        const [a, b, c, d] = [this.samples[index - 1], this.samples[index], this.samples[index + 1], this.samples[index + 2]];
        const t = place - index;
        return b + 0.5 * t * (c - a + t * (2 * a - 5 * b + 4 * c - d + t * (3 * (b - c) + d - a)));
      }
      process(_, [[exhaust], [intake]], parameters) {
        if (this.done) return false;
        if (!this.samples) return true;
        const rpm = Math.max(200, parameters.rpm[0]);
        const high = Math.min(1, rpm / REDLINE);
        const pull = Math.min(1, Math.max(0, parameters.load[0])) * Math.PI * 0.5;
        const levels = [Math.sin(pull) * (0.6 + 0.4 * high), Math.cos(pull) * (0.3 + 0.36 * high ** 1.4)];
        for (let i = 0; i < exhaust.length; i++) {
          while (this.phase >= this.next - 1e-9) this.sow(rpm);
          this.grains = this.grains.filter(({ from, half }) => this.phase < from + half * 2);
          for (const { from, half, spots } of this.grains) {
            const phase = this.phase - from;
            const level = Math.sin(Math.PI * phase / (half * 2)) ** 1.5;
            exhaust[i] += level * (levels[0] * this.read(0, spots[0], phase) + levels[1] * this.read(1, spots[1], phase));
            intake[i] += level * (levels[0] * this.read(2, spots[2], phase) + levels[1] * this.read(3, spots[3], phase));
          }
          this.phase += rpm / 120 / sampleRate;
        }
        return true;
      }
    }
    registerProcessor("car-engine", CarEngine);
  };

  // <stdin>
  engineProcessor();
})();
