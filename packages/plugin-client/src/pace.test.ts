import assert from "node:assert/strict";
import { mock, test } from "node:test";

import { pace } from "./pace.ts";

// Let a read's promise settle, so `pace` sees it finish.
const settle = () => new Promise<void>((done) => setImmediate(done));

// PERF-023, D-APP-080: reads start at least the gap apart, and wants inside
// the gap make one trailing read, so a busy job cannot set the pace.
test("wants inside the gap make one read when it ends", async () => {
  mock.timers.enable({ apis: ["setTimeout", "Date"], now: 10_000 });
  try {
    const starts: number[] = [];
    const reads = pace(async () => void starts.push(Date.now()), 500, 30_000);
    await settle();
    assert.deepEqual(starts, [10_000]);

    for (const at of [100, 200, 300]) {
      mock.timers.tick(at - (Date.now() - 10_000));
      reads.want();
    }
    await settle();
    assert.deepEqual(starts, [10_000], "no read inside the gap");

    mock.timers.tick(200);
    await settle();
    assert.deepEqual(starts, [10_000, 10_500], "one trailing read when the gap ends");

    mock.timers.tick(1_000);
    await settle();
    assert.equal(starts.length, 2, "nothing more without a want");
    reads.stop();
  } finally {
    mock.timers.reset();
  }
});

test("a want after the gap reads at once, and the fallback reads when nothing changes", async () => {
  mock.timers.enable({ apis: ["setTimeout", "Date"], now: 0 });
  try {
    const starts: number[] = [];
    const reads = pace(async () => void starts.push(Date.now()), 500, 30_000);
    await settle();
    mock.timers.tick(600);
    reads.want();
    await settle();
    assert.deepEqual(starts, [0, 600]);

    mock.timers.tick(30_000);
    await settle();
    assert.deepEqual(starts, [0, 600, 30_600]);
    reads.stop();
  } finally {
    mock.timers.reset();
  }
});

test("a want during a read makes one more read after it, and stop ends all", async () => {
  mock.timers.enable({ apis: ["setTimeout", "Date"], now: 0 });
  try {
    let finish = () => {};
    let count = 0;
    const reads = pace(
      () => {
        count += 1;
        return new Promise<void>((done) => (finish = done));
      },
      500,
      30_000,
    );
    reads.want();
    reads.want();
    assert.equal(count, 1, "reads never overlap");
    mock.timers.tick(700);
    finish();
    await settle();
    assert.equal(count, 2, "one read for both wants");

    reads.stop();
    finish();
    await settle();
    mock.timers.tick(60_000);
    reads.want();
    await settle();
    assert.equal(count, 2, "no read after stop");
  } finally {
    mock.timers.reset();
  }
});
