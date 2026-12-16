const assert = require("node:assert/strict");
const { chromium } = require("playwright");
const { pathToFileURL } = require("node:url");
(async () => {
  const browser = await chromium.launch();
  try {
    const page = await browser.newPage({
      viewport: { width: 1280, height: 830 },
    });
    page.setDefaultTimeout(5000);
    const errors = [];
    page.on("pageerror", (err) => errors.push(err.message));
    page.on("request", (r) => {
      if (/^https?:/.test(r.url())) errors.push(r.url());
    });
    await page.context().setOffline(true);
    await page.goto(pathToFileURL(process.argv[2]).href);
    const samples = require("./catalog.json");
    assert.equal(await page.locator("article").count(), samples.length);
    assert.ok(
      await page.evaluate(() =>
        [...document.images].every((i) => i.naturalWidth > 0),
      ),
    );
    const flows = ["all", "ltr-ttb", "rtl-ttb", "ttb-rtl", "ttb-ltr", "all"];
    for (const [i, flow] of flows.entries()) {
      const n = samples.filter(
        (s) => flow === "all" || s.inline + "-" + s.block === flow,
      ).length;
      assert.ok(n > 0);
      await page
        .locator("#filters button")
        .nth(i % 5)
        .click();
      assert.equal(await page.locator("article").count(), n);
    }
    await page.fill("input", "Chinese");
    assert.equal(await page.locator("article").count(), 2);
    await page.fill("input", "");
    for (const id of ["columns", "chinese", "joins"]) {
      await page.click("#" + id);
      assert.equal(await page.locator("dialog[open] section").count(), 2);
      await page.locator("section button").first().click();
      assert.equal(await page.locator(".zoom").count(), 1);
      await page.locator("select").last().selectOption("russian-arches");
      assert.equal(
        await page.locator("section h2").last().innerText(),
        "Russian",
      );
      await page.keyboard.press("Escape");
    }
    await page.setViewportSize({ width: 375, height: 720 });
    assert.ok(
      await page.evaluate(() => document.documentElement.scrollWidth <= 375),
    );
    await page.locator(".thumb").first().click();
    assert.equal(await page.locator("dialog[open] img").count(), 1);
    await page.click("#close");
    await page.locator("article .bar button").first().click();
    assert.ok(
      await page.evaluate(() => {
        let d = document.querySelector("dialog");
        return d.scrollWidth <= d.clientWidth;
      }),
    );
    assert.deepEqual(errors, []);
    console.log(
      "Decoded images, direction filters, text search, single & paired view, zoom, sample switching, mobile layout and offline checks passed.",
    );
  } finally {
    await browser.close();
  }
})().catch((err) => {
  console.error(err.message.slice(0, 500));
  process.exitCode = 1;
});
