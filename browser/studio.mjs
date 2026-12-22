import {inspect, axePath} from "./accessibility.mjs";
import {chromium} from "playwright";
import assert from "node:assert/strict";

const browser = await chromium.launch({channel: process.env.CHROME_CHANNEL || "chrome"});

async function checkStudio(port) {
  const base = "http://127.0.0.1:" + port;
  const page = await browser.newPage({viewport: {width: 1280, height: 900}});
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  page.on("response", r => { if (r.status() >= 400) errors.push([r.status(), r.url()]); });
  await page.route("**/*", route => {
    if (new URL(route.request().url()).origin === base) return route.continue();
    errors.push(route.request().url());
    return route.abort();
  });
  await page.addInitScript({path: axePath});
  await page.goto(base + "/studio");
  if (port === 4142) await page.locator(".phx-connected").waitFor({timeout: 8000});
  await page.locator("#stage #n-count output").waitFor({timeout: 8000});

  // 1. Sensitive action denied without confirmation, then dispatched with confirmation, then deduplicated on retry.
  const ackBtn = page.getByRole("button", {name: /Acknowledge EV-02/});
  await ackBtn.click();
  await page.locator("#studio-status").filter({hasText: "E_DENIED"}).waitFor({timeout: 5000});
  assert.equal((await page.locator("#stage #n-count output").innerText()).trim(), "3");

  await page.getByRole("checkbox", {name: /Confirm sensitive actions/}).check();
  await ackBtn.click();
  await page.locator("#stage #n-count output").filter({hasText: "2"}).waitFor({timeout: 5000});

  await page.getByRole("button", {name: "Replay last event ID"}).click();
  await page.locator("#studio-status").filter({hasText: "retry"}).waitFor({timeout: 5000});
  assert.equal((await page.locator("#stage #n-count output").innerText()).trim(), "2");

  // 2. Append a new component via real append frame while retaining dirty input.
  const filter = page.locator("#stage input[name='filter']");
  await filter.fill("pump");
  await page.getByRole("button", {name: "Append node"}).click();
  await page.locator("#stage").getByText("New component").waitFor({timeout: 5000});
  assert.equal(await filter.inputValue(), "pump");

  // 3. Revision gap rejected (E_REV) and authenticated snapshot recovers cleanly.
  await page.getByRole("button", {name: "Test revision gap"}).click();
  await page.locator("#studio-status").filter({hasText: "E_REV"}).waitFor({timeout: 5000});
  await page.getByRole("button", {name: "Authenticated snapshot"}).click();
  await page.locator("#studio-status").filter({hasText: "ok"}).waitFor({timeout: 5000});
  assert.equal(await filter.inputValue(), "pump");

  // 4. Accessibility check at desktop and mobile widths.
  await inspect(page);
  await page.setViewportSize({width: 360, height: 800});
  assert(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
  await inspect(page);

  assert.deepEqual(errors, []);
  console.log("PASS studio", port);
  await page.close();
}

try {
  for (const port of [4141, 4142]) {
    await checkStudio(port);
  }
} finally {
  await browser.close();
}
