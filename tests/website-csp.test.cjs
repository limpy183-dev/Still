const { test } = require('node:test');
const assert = require('node:assert/strict');
const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');

const website = path.join(__dirname, '../website');

for (const file of fs.readdirSync(website).filter(file => file.endsWith('.html'))) {
  test(`${file} has a CSP that allows its own scripts`, () => {
    const html = fs.readFileSync(path.join(website, file), 'utf8');
    const csps = [...html.matchAll(/<meta http-equiv="Content-Security-Policy" content="([^"]+)">/g)];
    assert.equal(csps.length, 1);
    assert.ok(csps[0].index < html.search(/<script|<link/), 'CSP must come before scripts and styles');
    const scriptSrc = csps[0][1].split(';').map(d => d.trim()).find(d => d.startsWith('script-src '));
    assert.ok(!/unsafe-inline|unsafe-eval|\*/.test(scriptSrc), scriptSrc);
    // Editing an inline script changes its hash: update the CSP on every page with it.
    for (const [, code] of html.matchAll(/<script>([\s\S]*?)<\/script>/g)) {
      const hash = `'sha256-${crypto.createHash('sha256').update(code).digest('base64')}'`;
      assert.ok(scriptSrc.includes(hash), `inline script not allowed by CSP: ${code}`);
    }
    for (const [, src] of html.matchAll(/<script src="([^"]+)"/g)) assert.ok(!/^(https?:)?\/\//.test(src), src);
    assert.doesNotMatch(html, /\son[a-z]+=|javascript:/, 'inline handlers are blocked by the CSP');
  });
}
