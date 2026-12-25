import { h, replace, s } from "./dom";
import { clock } from "./format";

export interface Series {
  time: number;
  value: number;
}

export interface ChartOptions {
  title: string;
  color: string;
  /** A fixed top of the scale, or null to fit the data. */
  max: number | null;
  /** The smallest top of the scale, so that noise near zero does not fill the chart. */
  minMax: number;
  /** Tick values are multiples of this unit times 1, 2, 2.5 or 5. */
  unit: number;
  format: (value: number) => string;
  from: number;
  to: number;
}

const HEIGHT = 150;
const PAD = { top: 10, right: 12, bottom: 22, left: 58 };

/** A round top of the scale and its ticks. */
export function scale(max: number, unit: number): number[] {
  const goal = Math.max(max, unit * 1e-3) / unit;
  const power = 10 ** Math.floor(Math.log10(goal / 4));
  const step = ([1, 2, 2.5, 5, 10].find((m) => m * power * 4 >= goal) ?? 10) * power;
  const count = Math.max(1, Math.ceil(goal / step - 1e-9));
  return Array.from({ length: count + 1 }, (_, i) => i * step * unit);
}

/** Splits a series where samples are missing, for example during standby. */
export function segments(points: Series[]): Series[][] {
  const gaps = points.slice(1).map((p, i) => p.time - (points[i]?.time ?? p.time));
  const usual = [...gaps].sort((a, b) => a - b)[Math.floor(gaps.length / 2)] ?? 0;
  const result: Series[][] = [];
  points.forEach((point, i) => {
    const gap = gaps[i - 1];
    if (gap === undefined || gap > Math.max(usual * 4, 15_000)) {
      result.push([]);
    }
    result.at(-1)?.push(point);
  });
  return result;
}

/** A line chart of one value over time with a crosshair that follows the pointer or the arrow keys. */
export class Chart {
  readonly element = h("figure", { class: "chart" });
  private readonly caption = h("figcaption", {});
  private readonly plot = h("div", { class: "plot" });
  private readonly tooltip = h("div", { class: "tooltip", hidden: true });
  private points: Series[] = [];
  private options: ChartOptions | null = null;
  /** The time under the crosshair, which stays in place when new data arrives. */
  private cursor: number | null = null;

  constructor(private readonly key: string) {
    this.element.append(this.caption, this.plot);
    if (typeof ResizeObserver !== "undefined") {
      new ResizeObserver(() => this.draw()).observe(this.plot);
    }
  }

  update(points: Series[], options: ChartOptions): void {
    this.points = points;
    this.options = options;
    this.draw();
  }

  private draw(): void {
    const { options, points } = this;
    if (!options) {
      return;
    }
    this.caption.textContent = options.title;
    if (points.length < 2) {
      replace(this.plot, h("p", { class: "empty" }, "Collecting data…"));
      return;
    }

    const width = Math.max(260, this.plot.clientWidth || 600);
    const highest = Math.max(options.minMax, ...points.map((p) => p.value));
    const ticks = scale(options.max ?? highest, options.unit);
    const top = ticks.at(-1) ?? 1;
    const x = (time: number) => PAD.left + ((time - options.from) / (options.to - options.from)) * (width - PAD.left - PAD.right);
    const y = (value: number) => HEIGHT - PAD.bottom - (Math.min(value, top) / top) * (HEIGHT - PAD.top - PAD.bottom);

    const grid = ticks.flatMap((tick) => [
      s("line", { class: "grid", x1: PAD.left, x2: width - PAD.right, y1: y(tick), y2: y(tick) }),
      s("text", { class: "tick", x: PAD.left - 8, y: y(tick) + 4, "text-anchor": "end" }, options.format(tick)),
    ]);
    // Labels show whole minutes, so five minutes are divided by five and longer times by four.
    const parts = options.to - options.from === 300_000 ? 5 : 4;
    const times = Array.from({ length: parts + 1 }, (_, i) => {
      const time = options.from + (i / parts) * (options.to - options.from);
      const anchor = i === 0 ? "start" : i === parts ? "end" : "middle";
      return s("text", { class: "tick", x: x(time), y: HEIGHT - 5, "text-anchor": anchor }, clock(time));
    });
    const marks = segments(points).flatMap((segment) => {
      const line = segment.map((p) => `${x(p.time).toFixed(1)},${y(p.value).toFixed(1)}`);
      const [first, last] = [segment[0], segment.at(-1)];
      if (!first || !last) {
        return [];
      }
      const area = `M${x(first.time).toFixed(1)},${y(0)}L${line.join("L")}L${x(last.time).toFixed(1)},${y(0)}Z`;
      return [
        s("path", { class: "area", d: area, fill: `var(${options.color})` }),
        s("path", { class: "line", d: `M${line.join("L")}`, stroke: `var(${options.color})` }),
      ];
    });

    const last = points.at(-1);
    const crosshair = s("g", { class: "crosshair" });
    const svg = s(
      "svg",
      {
        viewBox: `0 0 ${width} ${HEIGHT}`,
        width,
        height: HEIGHT,
        role: "img",
        tabindex: 0,
        "data-key": this.key,
        "aria-label": `${options.title}. Now ${last ? options.format(last.value) : "unknown"}, highest ${options.format(Math.max(...points.map((p) => p.value)))}. Use the arrow keys to read values.`,
      },
      ...grid,
      ...times,
      ...marks,
      crosshair,
    );

    const show = (time: number | null) => {
      this.cursor = time;
      const point = time === null ? undefined : nearest(points, time);
      crosshair.replaceChildren();
      this.tooltip.hidden = !point;
      if (point) {
        crosshair.append(
          s("line", { x1: x(point.time), x2: x(point.time), y1: PAD.top, y2: HEIGHT - PAD.bottom }),
          s("circle", { cx: x(point.time), cy: y(point.value), r: 4.5, fill: `var(${options.color})` }),
        );
        this.tooltip.replaceChildren(h("strong", {}, options.format(point.value)), ` ${clock(point.time, true)}`);
        const right = x(point.time) > width / 2;
        this.tooltip.style.left = right ? "auto" : `${x(point.time) + 10}px`;
        this.tooltip.style.right = right ? `${width - x(point.time) + 10}px` : "auto";
      }
    };
    svg.addEventListener("pointermove", (event) => {
      const box = svg.getBoundingClientRect();
      const inside = ((event.clientX - box.left) / box.width) * width;
      show(options.from + ((inside - PAD.left) / (width - PAD.left - PAD.right)) * (options.to - options.from));
    });
    svg.addEventListener("pointerleave", () => show(null));
    svg.addEventListener("blur", () => show(null));
    svg.addEventListener("keydown", (event) => {
      const step = event.key === "ArrowLeft" ? -1 : event.key === "ArrowRight" ? 1 : 0;
      if (step !== 0) {
        event.preventDefault();
        const index = this.cursor === null ? points.length - 1 : points.indexOf(nearest(points, this.cursor) as Series) + step;
        show(points[Math.min(points.length - 1, Math.max(0, index))]?.time ?? null);
      }
    });
    const cursor = this.cursor;
    replace(this.plot, svg, this.tooltip);
    show(cursor);
  }
}

function nearest(points: Series[], time: number): Series | undefined {
  return points.reduce<Series | undefined>((best, p) => (!best || Math.abs(p.time - time) < Math.abs(best.time - time) ? p : best), undefined);
}
