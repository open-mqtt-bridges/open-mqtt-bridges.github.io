import { cp, lstat, writeFile } from 'node:fs/promises';
import { loadCatalog } from './catalog.mjs';

// Nuxt owns the root. Each guide owns exactly one new top-level directory.
for (const { slug, archived, documentation } of await loadCatalog()) {
  if (archived) continue;
  const source = new URL(`../.output/guides/${slug}/`, import.meta.url);
  const target = new URL(`../.output/public/${slug}/`, import.meta.url);
  const guidePath = new URL(documentation).pathname;
  if (!(await lstat(new URL('getting-started.html', source))).isFile())
    throw new Error(`No guide entry point: ${slug}`);
  if (await lstat(target).catch((error) => (error.code === 'ENOENT' ? null : Promise.reject(error)))) {
    throw new Error(`Guide collides with existing Pages output: ${slug}`);
  }
  await cp(source, target, { recursive: true, force: false, errorOnExist: true });
  // Keep old guide URLs working on the static host without shipping a second landing page.
  await writeFile(
    new URL('index.html', target),
    `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>Getting started</title>
  <link rel="canonical" href="${documentation}">
  <meta http-equiv="refresh" content="0; url=${guidePath}">
</head>
<body><a href="${guidePath}">Getting started</a></body>
</html>
`,
    { flag: 'wx' },
  );
}
