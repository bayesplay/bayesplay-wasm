import { test, expect } from "bun:test";
import { predictive_plot, robustness_batch } from "../dist/index.js";

const spec = (family: string, parameters: Record<string, number | null>) => ({
  family,
  params: Object.entries(parameters).map(([name, value]) => ({ name, value })),
});
const likelihood = spec("normal", { mean: 99, se: 2 });
const prior = spec("normal", { mean: 1, sd: 3, ll: null, ul: null });
const normalDensity = (x: number, mean: number, sd: number) =>
  Math.exp(-0.5 * ((x - mean) / sd) ** 2) / (sd * Math.sqrt(2 * Math.PI));

test("marginal predictions match the analytic normal convolution", () => {
  const xs = new Float64Array([4, -2, 1, 4]);
  const points = predictive_plot(likelihood, prior, xs);
  expect(points.map((point: { x: number }) => point.x)).toEqual([...xs]);
  points.forEach((point: { x: number; y: number }) => {
    expect(point.y).toBeCloseTo(normalDensity(point.x, 1, Math.sqrt(13)), 9);
  });
  expect(predictive_plot(spec("normal", { mean: -99, se: 2 }), prior, xs)).toEqual(points);
});

test("point prior produces the sampling density", () => {
  const points = predictive_plot(likelihood, spec("point", { point: 1 }), new Float64Array([0, 1, 2]));
  points.forEach((point: { x: number; y: number }) => {
    expect(point.y).toBeCloseTo(normalDensity(point.x, 1, 2), 12);
  });
});

test("empty grids and failed evaluations preserve plotting conventions", () => {
  expect(predictive_plot(likelihood, prior, new Float64Array())).toEqual([]);
  const points = predictive_plot(likelihood, prior, new Float64Array([NaN, 1]));
  expect(points[0].y).toBeUndefined();
  expect(points[1].y).toBeCloseTo(normalDensity(1, 1, Math.sqrt(13)), 9);
});

test("malformed interfaces report errors", () => {
  expect(() => predictive_plot({}, prior, new Float64Array([0]))).toThrow("Failed to parse likelihood");
  expect(() => predictive_plot(likelihood, {}, new Float64Array([0]))).toThrow("Failed to parse prior");
});

test("the inline package exports robustness and reports invalid requests", () => {
  const request = {
    likelihood,
    alternative: prior,
    null: spec("point", { point: 0 }),
    vary: [{ name: "ll", lower: -1, upper: 1 }],
  };
  const sweep = robustness_batch(request);
  expect(sweep.x).toHaveLength(101);
  expect(sweep.original).toBeNull();
  expect(sweep.robust).toBeNull();
  expect(() => robustness_batch({ ...request, vary: [] })).toThrow("one or two parameters");
  expect(() => robustness_batch({})).toThrow("Failed to parse robustness request");
});
