// "A pause before you quit" for daily limits and the password someone else keeps, in preview mode (nothing is blocked).
// Waits out one real one-minute pause, so it takes a little over a minute.
const { _electron: electron } = require('./rust-launch.cjs');
const assert = require('node:assert/strict');
const fs = require('node:fs/promises');
const screenshot = require('./screenshot.cjs');

const PASSWORD = 'test-holder-password';

async function run() {
  await fs.mkdir('test-results', { recursive: true });
  const application = await electron.launch();
  const window = await application.firstWindow(), errors = [];
  window.on('pageerror', error => errors.push(error.message));
  const minutes = () => window.evaluate(() => prefs.websiteLimits.sites.find(site => site.domain === 'youtube.com')?.minutes);
  const until = (check, argument) => window.waitForFunction(check, argument, { timeout: 90000 });
  const select = value => window.locator('[data-domain="youtube.com"] [data-limit-minutes]').selectOption(value);
  const dialogClosed = () => window.waitForSelector('#password-dialog:not([open])', { state: 'attached' });
  const type = async (password, again) => {
    await window.locator('#password-input').fill(password);
    if (again !== undefined) await window.locator('#password-repeat').fill(again);
    await window.locator('#password-accept').click();
  };
  try {
    await window.waitForSelector('#selected-apps .app-row');
    await window.locator('[data-page="limits"]').click();
    await window.locator('[data-limit-website="youtube.com"]').click();
    await until(() => prefs.websiteLimits.sites.length === 1);

    // Off by default: a looser limit applies at once.
    assert.equal(await window.locator('#limit-pause-enabled').isChecked(), false);
    await select('45'); await until(() => prefs.websiteLimits.sites[0].minutes === 45);
    await select('30'); await until(() => prefs.websiteLimits.sites[0].minutes === 30);

    // On: stricter applies at once, looser waits, and saving preferences can't get around it.
    await window.locator('.limit-pause .switch').click(); await until(() => prefs.limitPause === 5);
    await window.locator('#limit-pause').fill('1'); await window.locator('#limit-pause').blur();
    await window.waitForSelector('#limit-pending:not([hidden])'); // shortening the wait waits too
    await window.locator('#limit-keep').click(); await until(() => prefs.limitPending === null);
    assert.equal(await window.locator('#limit-pause').inputValue(), '5');
    await select('120'); await window.waitForSelector('#limit-pending:not([hidden])');
    assert.equal(await minutes(), 30);
    assert.match(await window.locator('#limit-pending-list').innerText(), /youtube\.com stays at 30m a day/);
    assert.match(await window.locator('#limit-countdown').innerText(), /^0[45]:\d\d$/);
    await window.evaluate(() => window.still.savePreferences({ ...prefs, limitPause: 0, limitPending: null, websiteLimits: { sites: [] } }));
    assert.equal((await window.evaluate(() => window.still.bootstrap())).preferences.websiteLimits.sites[0].minutes, 30);
    await screenshot(application, window, 'test-results/limit-pause.png');
    await select('15'); await until(() => prefs.websiteLimits.sites[0].minutes === 15 && !prefs.limitPending);

    // The password: set it in Settings, and the recovery code is shown once.
    await window.locator('[data-page="settings"]').click();
    await window.locator('#holder-set').click();
    await type('short', 'short'); assert.match(await window.locator('#password-error').innerText(), /at least 6/);
    await type(PASSWORD, PASSWORD + 'x'); assert.match(await window.locator('#password-error').innerText(), /match/);
    await type(PASSWORD, PASSWORD);
    await window.waitForSelector('#recovery-code');
    const code = await window.locator('#recovery-code').innerText();
    assert.match(code, /^[0-9A-F]{4}-[0-9A-F]{4}-[0-9A-F]{4}$/);
    await screenshot(application, window, 'test-results/password-code.png');
    await window.locator('#confirm-accept').click();
    await window.waitForSelector('#holder-remove:not([hidden])');
    assert.equal(await window.locator('#holder-status').innerText(), 'PASSWORD SET');
    assert.equal(await window.locator('#remove-guard').isDisabled(), true);
    await window.locator('.holder-lock').scrollIntoViewIfNeeded();
    await screenshot(application, window, 'test-results/password-settings.png');

    // Tighter stays free; looser needs the password.
    await window.locator('[data-page="limits"]').click();
    assert.equal(await window.locator('#limit-pause-enabled').isDisabled(), true);
    await select('5'); await until(() => prefs.websiteLimits.sites[0].minutes === 5);
    await select('60'); await window.waitForSelector('#password-dialog[open]');
    await screenshot(application, window, 'test-results/password-prompt.png');
    await window.locator('#password-dialog .secondary-button').click(); await dialogClosed();
    await until(() => document.querySelector('[data-limit-minutes]').value === '5');
    await select('60'); await type('not the password');
    await window.waitForSelector('#toast.error.visible'); assert.equal(await minutes(), 5);
    await until(() => document.querySelector('[data-limit-minutes]').value === '5');
    await select('60'); await type(PASSWORD); await until(() => prefs.websiteLimits.sites[0].minutes === 60);
    await window.locator('[data-limit-remove]').click(); await type(code.toLowerCase().replaceAll('-', ' ')); await until(() => prefs.websiteLimits.sites.length === 0);

    // A session with no waiting period still can't be ended without it.
    await window.locator('[data-page="focus"]').click();
    await window.locator('#delay-enabled').uncheck();
    await window.locator('#start-button').click(); await window.locator('#confirm-accept').click(); // sets up preview protection
    await until(() => state.installed && !busy);
    await window.locator('#start-button').click(); await window.locator('#confirm-accept').click();
    await window.waitForSelector('.focus-card.running');
    assert.equal(await window.locator('#start-button span').innerText(), 'End with password');
    await assert.rejects(window.evaluate(() => window.still.end()), /Enter the password/);
    await screenshot(application, window, 'test-results/password-session.png');
    await window.locator('#start-button').click(); await type('not the password');
    await window.waitForSelector('#toast.error.visible');
    assert.ok((await window.evaluate(() => window.still.status())).session);
    await window.locator('#start-button').click(); await type(PASSWORD);
    await window.waitForSelector('.focus-card:not(.running)');

    // "I don't have the password" starts a day's wait that can be cancelled; the code removes it at once.
    await window.locator('[data-page="settings"]').click();
    await window.locator('#holder-reset').click(); await window.locator('#confirm-accept').click();
    await window.waitForSelector('#holder-reset-note:not([hidden])');
    const wait = (await window.evaluate(() => window.still.status())).lock.resetAt - Date.now();
    assert.ok(wait > 23.9 * 3600000 && wait <= 24 * 3600000);
    await window.locator('#holder-reset').click(); await window.waitForSelector('#holder-reset-note[hidden]', { state: 'attached' });
    await window.locator('#holder-remove').click(); await type(code);
    await window.waitForSelector('#holder-set:not([hidden])');
    assert.deepEqual(errors, []);
    console.log('Lock and limit-pause checks passed.');
  } finally {
    await application.close();
  }
}

// The pause running out is checked on a fresh profile, so the earlier 5-minute settings don't have to be waited out.
async function runOut() {
  const application = await electron.launch();
  const window = await application.firstWindow();
  try {
    await window.waitForSelector('#selected-apps .app-row');
    const set = (pause, count) => window.evaluate(([pause, count]) => window.still.setLimits({ pause, limits: { sites: [{ domain: 'youtube.com', minutes: count, bedtime: true }] } }), [pause, count]);
    await set(1, 15);
    const answer = await set(1, 60);
    assert.equal(answer.websiteLimits.sites[0].minutes, 15);
    assert.equal(answer.limitPending.limits.sites[0].minutes, 60);
    await window.waitForFunction(() => prefs.websiteLimits.sites[0]?.minutes === 60 && !prefs.limitPending, null, { timeout: 90000 });
    console.log('A pause that runs out applies the waiting limit.');
  } finally {
    await application.close();
  }
}

run().then(runOut).catch(error => { console.error(error); process.exitCode = 1; });
