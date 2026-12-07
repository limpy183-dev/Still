'use strict';
let websiteDraft;
const popularWebsites = ['youtube.com', 'reddit.com', 'instagram.com', 'facebook.com', 'x.com', 'tiktok.com', 'twitch.tv', 'netflix.com'];
async function addWebsite(context, address) {
  const input = $('#' + context + '-website-address'), button = $('#' + context + '-website-add');
  const selection = context === 'alert' ? alertApps : pickerSelection;
  const candidate = Websites.target(address || input.value);
  if (selection.size >= 100 && !selection.has(candidate.path)) throw Error('Choose up to 100 apps or websites.');
  button.disabled = true;
  try {
    // Select immediately. A slow icon download must not hold up the picker.
    mergeApps([candidate]);
    if (context === 'alert') {
      alertApps.set(candidate.path, candidate);
      alertChoices = [...new Map([...alertChoices, candidate].map(a => [a.path, a])).values()]; renderAlertApps();
    } else { pickerSelection.add(candidate.path); renderPicker(); }
    input.value = ''; save();
    api.websiteTarget?.(candidate.name).then(target => {
      mergeApps([target]);
      if (context === 'alert') { alertChoices = alertChoices.map(a => a.path === target.path ? target : a); renderAlertApps(); }
      else if ($('#picker-dialog').open) renderPicker();
      renderApps();
    }).catch(() => {});
  } finally { button.disabled = false; }
}
function renderWebsiteScreen() {
  const config = websiteDraft, preset = Websites.presets[config.mode] || Websites.presets.garden;
  const preview = $('#website-screen-preview'); preview.className = 'website-screen-preview ' + config.mode;
  $('#website-preview-title').textContent = config.mode === 'redirect' ? 'A more intentional destination.' : config.mode === 'custom' ? config.title || preset.title : preset.title;
  $('#website-preview-text').textContent = config.mode === 'redirect' ? config.redirect || 'Choose where your attention goes next.' : config.mode === 'custom' ? config.text || preset.text : preset.text;
  $('#website-custom-fields').hidden = config.mode !== 'custom'; $('#website-redirect-field').hidden = config.mode !== 'redirect';
  const img = $('#website-preview-image'); img.hidden = config.mode !== 'custom' || !config.image; if (!img.hidden) img.src = config.image;
  $('#website-image-remove').hidden = !config.image;
  $$('[name="website-screen"]').forEach(input => input.checked = input.value === config.mode);
}
function commitWebsiteScreen() {
  if (state.session) return;
  try {
    prefs.blockScreen = Websites.screen(websiteDraft, apps.filter(a => selected.has(a.path)));
    $('#website-screen-error').textContent = ''; save();
  } catch (error) { $('#website-screen-error').textContent = 'Not saved. ' + error.message; }
}
// Looks for the extension in Chrome/Edge profiles while Settings is open, until it turns up.
let extensionCheck;
async function checkExtension() {
  clearTimeout(extensionCheck);
  if (!api.websiteExtension || page !== 'settings' || document.hidden) return;
  const found = await api.websiteExtension().catch(() => null);
  if (found === null || page !== 'settings') return;
  $('#website-setup').classList.toggle('needs-setup', !found);
  const status = $('#website-extension-status');
  status.hidden = false; status.classList.toggle('found', found);
  setText(status, found ? 'Added in Chrome or Edge on this PC' : 'Not added to Chrome or Edge yet');
  if (!found) extensionCheck = setTimeout(checkExtension, 10000);
}
window.addEventListener('focus', checkExtension);
document.addEventListener('visibilitychange', checkExtension);
function updateWebsiteLock() {
  $('#website-screen-fields').disabled = !!state.session;
  $('#website-setup').disabled = !!state.session;
  $('#website-screen-locked').hidden = !state.session;
}
const limitChoices = [[0, 'No daily limit'], [1, '1 min a day'], [5, '5 min a day'], [15, '15 min a day'], [30, '30 min a day'], [45, '45 min a day'], [60, '1 hour a day'], [90, '1½ hours a day'], [120, '2 hours a day'], [180, '3 hours a day']];
const limitIcons = new Map();
// The app decides what takes effect: tighter settings at once, looser ones after "A pause before you quit" or with the
// password. The controls show what was asked for; the box above them says what still holds meanwhile.
const askedLimits = () => Websites.limits(prefs.limitPending?.limits ?? prefs.websiteLimits);
const askedPause = () => prefs.limitPending?.pause ?? prefs.limitPause ?? 0;
const dayLimit = minutes => minutes ? readableTime(minutes) + ' a day' : 'no daily limit';
function stillHeld(held, asked) {
  const kept = held.sites.flatMap(site => {
    const next = asked.sites.find(item => item.domain === site.domain);
    if (!next) return [`${site.domain} stays limited`];
    return [...(next.minutes !== site.minutes ? [`${site.domain} stays at ${dayLimit(site.minutes)}`] : []), ...(site.bedtime && !next.bedtime ? [`${site.domain} keeps its bedtime`] : [])];
  });
  if (JSON.stringify(held.bedtime) !== JSON.stringify(asked.bedtime)) kept.push(held.bedtime.on ? `bedtime stays ${held.bedtime.from}–${held.bedtime.to}` : 'bedtime stays off');
  if (prefs.limitPause !== askedPause()) kept.push(`the wait stays ${prefs.limitPause} min`);
  return kept.join(' · ');
}
function updateLimitCountdown() {
  if (!prefs.limitPending) return;
  const left = prefs.limitPending.at - Date.now();
  setText($('#limit-countdown'), left > 0 ? formatClock(left) : 'Applying now…');
}
function updateLimitLock() {
  const locked = !!state.lock, pause = askedPause();
  $('#limit-locked').hidden = !locked;
  $('#limit-pause-enabled').disabled = locked; $('#limit-pause').disabled = locked || !pause;
  $('#limit-pause-note').textContent = locked ? 'The password is in charge while it’s set.' : pause ? 'Turning this off or shortening it waits too.' : prefs.limitPending ? 'Switches off when the wait is over.' : 'Off: every change applies right away.';
}
let limitQueue = Promise.resolve();
function changeLimits(edit, pause) {
  limitQueue = limitQueue.then(async () => {
    const request = { limits: edit(askedLimits()), pause: pause ?? askedPause() };
    let view = await api.setLimits(request);
    if (view.needsPassword) {
      const password = await askPassword('Give yourself more time?', 'This loosens a daily limit, so it needs the password.');
      if (password === null) return;
      view = await api.setLimits({ ...request, password });
    }
    Object.assign(prefs, view);
  }).catch(error => toast(error.message, true)).then(renderLimits);
}
function renderLimits() {
  const config = askedLimits();
  $('#bedtime-on').checked = config.bedtime.on; $('#bedtime-from').disabled = $('#bedtime-to').disabled = !config.bedtime.on; $('#bedtime-from').value = config.bedtime.from; $('#bedtime-to').value = config.bedtime.to;
  $('#limit-list').innerHTML = config.sites.length ? config.sites.map((site, index) => {
    const known = apps.find(a => a.path === 'website:' + site.domain && a.icon) || { name: site.domain, path: 'website:' + site.domain, icon: limitIcons.get(site.domain) };
    const choices = limitChoices.some(([m]) => m === site.minutes) ? limitChoices : [...limitChoices, [site.minutes, readableTime(site.minutes) + ' a day']];
    return `<div class="limit-row" data-domain="${escapeHtml(site.domain)}">${appIcon(known, index)}<strong>${escapeHtml(site.domain)}</strong><select data-limit-minutes aria-label="Daily time on ${escapeHtml(site.domain)}">${choices.map(([m, label]) => `<option value="${m}"${m === site.minutes ? ' selected' : ''}>${label}</option>`).join('')}</select><label class="limit-bedtime"><input type="checkbox" data-limit-bedtime${site.bedtime ? ' checked' : ''}> Bedtime</label><button type="button" class="icon-button" data-limit-remove aria-label="Stop limiting ${escapeHtml(site.domain)}">${icon('close')}</button></div>`;
  }).join('') : '<p class="limit-empty">No limits yet. Start with one of the usual suspects below.</p>';
  const left = Websites.recommended.filter(host => !config.sites.some(site => site.domain === host));
  $('#limit-suggestions').innerHTML = left.length ? '<span class="website-hint">Recommended:</span>' + left.map(host => `<button type="button" class="group-chip" data-limit-website="${host}">+ ${host}</button>`).join('') : '';
  $('#limit-pause-enabled').checked = askedPause() > 0; $('#limit-pause').value = askedPause() || 5;
  $('#limit-pending').hidden = !prefs.limitPending;
  if (prefs.limitPending) $('#limit-pending-list').textContent = `Until then: ${stillHeld(Websites.limits(prefs.websiteLimits), config)}.`;
  updateLimitLock(); updateLimitCountdown();
}
function addLimit(address) {
  const domain = Websites.domain(address.trim()), config = askedLimits();
  if (config.sites.some(site => site.domain === domain)) throw Error(domain + ' already has a limit.');
  if (config.sites.length >= 100) throw Error('Limit up to 100 websites.');
  changeLimits(current => ({ ...current, sites: [...current.sites, { domain, minutes: 30, bedtime: true }] }));
  $('#limit-address').value = '';
  api.websiteTarget?.(domain).then(target => { limitIcons.set(domain, target.icon); renderLimits(); }).catch(() => {});
}
function editLimit(domain, change) {
  changeLimits(config => ({ ...config, sites: config.sites.flatMap(site => site.domain !== domain ? [site] : change ? [{ ...site, ...change }] : []) }));
}
function initLimits() {
  renderLimits();
  api.websiteIcons?.(askedLimits().sites.map(site => Websites.target(site.domain))).then(found => { for (const target of found) limitIcons.set(target.name, target.icon); renderLimits(); }).catch(() => {});
  const tryAdd = address => { try { addLimit(address); } catch (error) { toast(error.message, true); } };
  $('#limit-add').onclick = () => tryAdd($('#limit-address').value);
  $('#limit-address').onkeydown = event => { if (event.key === 'Enter') { event.preventDefault(); tryAdd($('#limit-address').value); } };
  $('#limit-suggestions').onclick = event => { const button = event.target.closest('[data-limit-website]'); if (button) tryAdd(button.dataset.limitWebsite); };
  $('#limit-list').onchange = event => {
    const domain = event.target.closest('[data-domain]')?.dataset.domain; if (!domain) return;
    if (event.target.matches('[data-limit-minutes]')) editLimit(domain, { minutes: Number(event.target.value) });
    if (event.target.matches('[data-limit-bedtime]')) editLimit(domain, { bedtime: event.target.checked });
  };
  $('#limit-list').onclick = event => { const button = event.target.closest('[data-limit-remove]'); if (button) editLimit(button.closest('[data-domain]').dataset.domain, null); };
  for (const [id, field] of [['bedtime-from', 'from'], ['bedtime-to', 'to'], ['bedtime-on', 'on']]) $('#' + id).onchange = () => {
    const value = field === 'on' ? $('#' + id).checked : $('#' + id).value;
    changeLimits(config => ({ ...config, bedtime: { ...config.bedtime, [field]: value } }));
  };
  $('#limit-pause-enabled').onchange = () => changeLimits(config => config, $('#limit-pause-enabled').checked ? Number($('#limit-pause').value) || 5 : 0);
  $('#limit-pause').onchange = () => {
    const minutes = Number($('#limit-pause').value);
    if (!Number.isInteger(minutes) || minutes < 1 || minutes > 120) { toast('Choose a waiting period from 1 to 120 minutes.', true); return renderLimits(); }
    changeLimits(config => config, minutes);
  };
  // Cancelling asks for what is already in force, which clears whatever was waiting.
  $('#limit-keep').onclick = () => changeLimits(() => Websites.limits(prefs.websiteLimits), prefs.limitPause);
  api.onLimits?.(view => { Object.assign(prefs, view); renderLimits(); });
}
function initWebsites() {
  initLimits();
  websiteDraft = { ...Websites.screen(prefs.blockScreen) };
  $('#website-screen-title').value = websiteDraft.title; $('#website-screen-text').value = websiteDraft.text; $('#website-redirect').value = websiteDraft.redirect;
  renderWebsiteScreen(); updateWebsiteLock();
  for (const context of ['picker', 'alert']) {
    const input = $('#' + context + '-website-address');
    $('#' + context + '-website-add').onclick = () => addWebsite(context).catch(error => toast(error.message, true));
    input.onkeydown = event => { if (event.key === 'Enter') { event.preventDefault(); $('#' + context + '-website-add').click(); } };
  }
  $('#website-suggestions').innerHTML = popularWebsites.map(host => `<button type="button" class="group-chip" data-website="${host}">${host.replace('.com', '').replace('.tv', '')}</button>`).join('');
  $('#website-suggestions').onclick = event => { const button = event.target.closest('[data-website]'); if (button) addWebsite('picker', button.dataset.website).catch(error => toast(error.message, true)); };
  $$('[data-picker-kind]').forEach(button => button.onclick = () => {
    pickerKind = button.dataset.pickerKind;
    $$('[data-picker-kind]').forEach(item => { item.classList.toggle('selected', item === button); item.setAttribute('aria-pressed', item === button ? 'true' : 'false'); });
    renderPicker();
  });
  $$('[name="website-screen"]').forEach(input => input.onchange = () => { websiteDraft.mode = input.value; renderWebsiteScreen(); commitWebsiteScreen(); });
  for (const [id, field] of [['website-screen-title', 'title'], ['website-screen-text', 'text'], ['website-redirect', 'redirect']]) {
    $('#' + id).oninput = () => { websiteDraft[field] = $('#' + id).value; renderWebsiteScreen(); };
    $('#' + id).onchange = commitWebsiteScreen;
  }
  $('#website-image-pick').onclick = () => act(async () => {
    if (!api.websiteImage) throw Error('Choose an image in the Windows app.');
    const image = await api.websiteImage(); if (!image) return;
    websiteDraft.image = image; renderWebsiteScreen(); commitWebsiteScreen();
  }, $('#website-image-pick'));
  $('#website-image-remove').onclick = () => { websiteDraft.image = ''; renderWebsiteScreen(); commitWebsiteScreen(); };
  $('#website-setup').onclick = () => act(async () => {
    if (!api.websiteSetup || state.demo) throw Error('Browser setup is available in the installed Windows app, outside preview mode.');
    if (!state.installed || !state.websiteBlocking || !state.websiteLimits) applyStatus(await api.install());
    const { directory } = await api.websiteSetup();
    $('#website-setup-path').textContent = directory;
    await api.websiteStore(); checkExtension();
  }, $('#website-setup'));
  $('#website-store-open').onclick = () => api.websiteStore?.();
  api.websiteIcons?.(apps.filter(Websites.isWebsite)).then(enriched => { mergeApps(enriched); renderApps(); }).catch(() => {});
}
