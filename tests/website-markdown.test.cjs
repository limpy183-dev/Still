const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

// The changelog turns GitHub release notes (which include merged pull request titles) into HTML.
const src = fs.readFileSync(path.join(__dirname, '../website/js/site.js'), 'utf8');
const code = src.slice(src.indexOf('  const esc ='), src.indexOf('  // Hand-written notes stay'));
const markdown = new Function(`${code}; return markdown;`)();

test('release notes keep their links', () => {
  assert.equal(markdown('- Fix by @alice in https://github.com/o/r/pull/1 and [notes](https://x.y/z)'),
    '<ul><li>Fix by <a href="https://github.com/alice" rel="noopener">@alice</a> in ' +
    '<a href="https://github.com/o/r/pull/1" rel="noopener">https://github.com/o/r/pull/1</a> and ' +
    '<a href="https://x.y/z" rel="noopener">notes</a></li></ul>');
});

test('a crafted link cannot break out of its href', () => {
  const html = markdown('[notes](https://x/(https://e/x/onmouseover=location=/javascript:alert%281%29/.source+)');
  assert.equal(html, '<p><a href="https://x/(https://e/x/onmouseover=location=/javascript:alert%281%29/.source+" rel="noopener">notes</a></p>');
});
