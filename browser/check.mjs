import {inspect, axePath} from "./accessibility.mjs";
import {chromium} from "playwright";
import assert from "node:assert/strict";

const browser = await chromium.launch({channel: process.env.CHROME_CHANNEL || "chrome"});
console.log(browser.version());

async function check(port, width, js) {
  const base = "http://127.0.0.1:" + port;
  const ctx = await browser.newContext({viewport: {width, height: 800}, javaScriptEnabled: js});
  const page = await ctx.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("response", r => { if (r.status() >= 400) errors.push([r.status(), r.url()]); });
  await page.route("**/*", route => {
    if (new URL(route.request().url()).origin === base) return route.continue();
    errors.push(route.request().url());
    return route.abort();
  });
  try {
    const head = await page.request.head(base);
    assert.equal(head.status(), 200);
    assert.equal((await head.body()).length, 0);
    assert.match(head.headers()["content-security-policy"], /frame-ancestors 'none'/);
    const missing = await page.request.get(base + "/missing");
    assert.equal(missing.status(), 404);
    const denied = await page.request.get(base, {headers: {Origin: "https://example.invalid"}});
    assert.equal(denied.status(), 403);
    const deniedWrite = await page.request.post(base + "/event", {headers: {Origin: "https://example.invalid"}, data: {}});
    assert([403, 404, 405].includes(deniedWrite.status()));

    if (js) await page.addInitScript({path: axePath});
    const response = await page.goto(base);
    assert.equal(response.status(), 200);
    assert.equal(response.headers()["content-security-policy"], head.headers()["content-security-policy"]);

    const input = page.getByRole("textbox", {name: "Filter evidence"});
    await input.waitFor({timeout: 5000});
    if (port === 4142 && js) await page.locator(".phx-connected").waitFor({timeout: 5000});

    // Keyboard-only navigation: Tab through header links until the filter textbox receives focus.
    let focused = false;
    for (let step = 0; step < 6; step++) {
      await page.keyboard.press("Tab");
      if (await page.evaluate(() => document.activeElement?.id === "field-filter")) {
        focused = true;
        break;
      }
    }
    assert(focused, "Keyboard Tab navigation must reach field-filter");
    await page.keyboard.type("pump");

    if (js) {
      await page.getByText(/EV-02 reviewed/).waitFor({timeout: 8000});
      assert(await page.evaluate(() => {
        const el = document.activeElement;
        return el?.id === "field-filter" && el.selectionStart === 4;
      }));
      assert.match(await page.locator("#n-count output").innerText(), /2/);
    } else {
      await Promise.all([page.waitForURL(/filter=pump/), page.keyboard.press("Enter")]);
    }

    assert.equal(await page.locator("main").getAttribute("data-rev"), "3");
    assert.match(await page.locator("#n-count output").innerText(), /2/);
    assert.equal(await input.inputValue(), "pump");
    assert.equal(await page.locator("#n-records li:visible").count(), 2);
    assert.equal(await page.getByRole("table").count(), 2);
    assert.equal(await page.locator("#n-telemetry th[scope='col']").count(), 4);
    assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    if (js) await inspect(page);
    assert.deepEqual(errors, []);
    console.log("PASS", port, width, js);
  } finally {
    await ctx.close();
  }
}

try {
  for (const width of [360, 768, 1440]) {
    for (const js of [true, false]) {
      const results = await Promise.allSettled([4141, 4142].map(port => check(port, width, js)));
      for (const result of results) {
        if (result.status === "rejected") {
          console.error(result.reason);
          process.exitCode = 1;
        }
      }
    }
  }
} finally {
  await browser.close();
}
