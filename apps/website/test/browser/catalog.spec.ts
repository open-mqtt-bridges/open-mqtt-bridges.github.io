import { expect, test } from '@playwright/test';
import catalog from '../../../../bridges.json' with { type: 'json' };

test('search works with the keyboard at 320 pixels', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto('/');
  const search = page.getByRole('searchbox', { name: 'Find a bridge' });
  const cards = page.locator('article[data-bridge]');
  await expect(search).toBeVisible();
  await expect(cards).toHaveCount(catalog.length);

  await search.fill('modbus');
  await expect(cards).toHaveCount(1);
  await expect(cards.first()).toHaveAttribute('data-bridge-slug', 'modbus');
  await search.fill('missing-device-fixture');
  await expect(page.getByText('No matching bridges')).toBeVisible();
  await expect(cards).toHaveCount(0);

  await search.press('Tab');
  const reset = page.getByRole('button', { name: 'Clear search' });
  await expect(reset).toBeFocused();
  await reset.press('Enter');
  await expect(search).toBeFocused();
  await expect(search).toHaveValue('');
  await expect(cards).toHaveCount(catalog.length);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(320);
  expect(errors).toEqual([]);
});

test('the website bridge menu works with the keyboard at 320 pixels', async ({ page }) => {
  await page.goto('/imprint');
  const brand = page.getByRole('link', { name: 'Open MQTT Bridges home' });
  const trigger = page.getByRole('button', { name: 'Bridges', exact: true });
  const brandRight = await brand.evaluate((link) => {
    const contents = document.createRange();
    contents.selectNodeContents(link);
    return contents.getBoundingClientRect().right;
  });
  const triggerLeft = await trigger.evaluate((button) => button.getBoundingClientRect().left);
  expect(brandRight).toBeLessThanOrEqual(triggerLeft);
  await trigger.press('Enter');
  const menu = page.getByRole('menu');
  for (const { name, documentation } of catalog) {
    await expect(menu.getByRole('menuitem', { name, exact: true })).toHaveAttribute('href', documentation);
  }
  await page.keyboard.press('Escape');
  await expect(trigger).toBeFocused();
  await expect(menu).toBeHidden();

  await trigger.press('Enter');
  await menu.getByRole('menuitem', { name: 'All bridges' }).press('Enter');
  await expect(page).toHaveURL('/#bridges');
});

for (const width of [320, 1280]) {
  test(`the guide bridge menu links to the directory and other guides at ${width} pixels`, async ({ page }) => {
    await page.setViewportSize({ width, height: 780 });
    await page.goto('/modbus/configuration');
    if (width === 320) {
      await page.getByRole('button', { name: 'mobile navigation' }).click();
    }

    await page.getByRole('button', { name: 'Bridges', exact: true }).press('Enter');
    await expect(page.getByRole('link', { name: 'All bridges', exact: true })).toHaveAttribute(
      'href',
      'https://open-mqtt-bridges.github.io/#bridges',
    );
    for (const { slug, name, documentation } of catalog) {
      await expect(page.getByRole('link', { name, exact: true })).toHaveAttribute(
        'href',
        slug === 'modbus' ? '/modbus/getting-started' : documentation,
      );
    }
    await page.getByRole('link', { name: 'Modbus', exact: true }).click();
    await expect(page).toHaveURL('/modbus/getting-started');
    await expect(page.getByRole('heading', { name: 'Getting started', level: 1 })).toBeVisible();
  });
}

test('guide branding links home and the outline includes subsection headings', async ({ page }) => {
  await page.setViewportSize({ width: 1575, height: 1273 });
  await page.goto('/adguardhome/configuration');
  const home = page.getByRole('link', { name: 'Open MQTT Bridges', exact: true });
  const bridgeBrand = page.getByRole('navigation', { name: 'Sidebar Navigation' }).locator('.bridge-brand');
  await expect(home.locator('img')).toBeVisible();
  await expect(home).toHaveAttribute('href', '/#bridges');
  await expect(bridgeBrand).toHaveText('AdGuard Home MQTT Bridge');
  await expect(bridgeBrand.locator('img')).toBeVisible();

  const outline = page.getByRole('navigation', { name: 'On this page' });
  const section = outline.getByRole('link', { name: 'MQTT TLS certificates', exact: true });
  await section.click();
  await expect(page).toHaveURL('/adguardhome/configuration#mqtt-tls-certificates');

  await home.click();
  await expect(page).toHaveURL('/#bridges');
});

test('the legacy PocketBase URL opens Getting started with its bridge logo', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 780 });
  await page.goto('/pocketbase/');
  await expect(page).toHaveURL('/pocketbase/getting-started');
  await expect(page.getByRole('heading', { name: 'Getting started', level: 1 })).toBeVisible();
  const bridgeBrand = page.getByRole('navigation', { name: 'Sidebar Navigation' }).locator('.bridge-brand');
  await expect(bridgeBrand).toHaveText('PocketBase MQTT Bridge');
  await expect(bridgeBrand.locator('img')).toBeVisible();
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });

  test('preserves native catalog links and hides search', async ({ page, request }) => {
    await page.goto('/');
    await expect(page.locator('form[data-search-form]')).toBeHidden();
    await expect(page.locator('article[data-bridge]')).toHaveCount(catalog.length);
    for (const { name, slug, documentation, repository, documentationType } of catalog) {
      const card = page.locator(`article[data-bridge-slug="${slug}"]`);
      await expect(card).toBeVisible();
      await expect(card.getByRole('link', { name: `${name} on GitHub` })).toHaveAttribute('href', repository);
      const docs = `${name} ${documentationType === 'readme' ? 'README documentation' : 'documentation'}`;
      const docsLink = card.getByRole('link', { name: docs, exact: true });
      await expect(docsLink).toBeVisible();
      await expect(docsLink).toHaveAttribute('href', documentation);
    }
    expect((await request.get('/modbus/configuration')).ok()).toBeTruthy();
  });
});
