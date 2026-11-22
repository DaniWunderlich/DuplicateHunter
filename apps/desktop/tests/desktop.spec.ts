import { test, expect } from '@playwright/test';
const root = '/workspace/fixtures/desktop-demo';
test.beforeEach(async ({request}) => {
  const response = await request.post('/__test__/invoke', {data: {command:'reset',args:{}}});
  expect(await response.json()).toEqual({value:null});
});
async function scan(page: import('@playwright/test').Page, path = root) {
  await page.goto('/');
  await page.getByRole('navigation', {name: 'Navigation'}).getByRole('button', {name:'Scan', exact:true}).click();
  await page.getByLabel('Scanverzeichnisse', {exact:true}).fill(path);
  await page.getByRole('button', {name:'Scan starten'}).click();
  await expect(page.getByRole('heading', {name:'Dein Dateibestand im Überblick'})).toBeVisible();
}
test('scan, drill-down, outside copies and file reveal use Rust analysis', async ({page}) => {
  await scan(page);
  await page.getByRole('button', {name:'desktop-demo', exact:true}).click();
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.screenshot({path:'/workspace/screenshots/treemap-overview.png', fullPage:true});
  await page.getByRole('button', {name:'downloads', exact:true}).click();
  await page.getByRole('button', {name:'Duplikate in diesem Bereich'}).click();
  await page.getByLabel('Name oder Pfad', {exact:true}).fill('original');
  await page.getByLabel('Dateiendung', {exact:true}).fill('txt');
  await page.getByRole('button', {name:'Filter anwenden'}).click();
  await page.getByRole('button', {name:'original.txt', exact:true}).click();
  await expect(page.getByText('Außerhalb des Bereichs', {exact:true})).toBeVisible();
  await expect(page.getByText(root+'/backup/renamed.bin', {exact:true})).toBeVisible();
  await page.locator('.locations li').filter({hasText:root+'/backup/renamed.bin'}).getByRole('button', {name:'In Treemap zeigen'}).click();
  await expect(page.getByRole('navigation', {name:'Breadcrumbs'})).toContainText('backup');
  await expect(page.getByText(root+'/backup/renamed.bin', {exact:true})).toBeVisible();
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.screenshot({path:'/workspace/screenshots/treemap-desktop.png', fullPage:true});
});
test('all modes, zero-weight entries and breadcrumbs stay accessible', async ({page}) => {
  await scan(page);
  await page.getByRole('button', {name:'desktop-demo', exact:true}).click();
  await page.getByLabel('Visualisierung').selectOption('files');
  await expect(page.getByRole('button', {name:'empty-a', exact:true})).toBeVisible();
  await page.getByLabel('Visualisierung').selectOption('duplicates');
  await page.getByRole('button', {name:/empty-a/}).last().click();
  await expect(page.getByText(root+'/empty-a', {exact:true})).toBeVisible();
  await page.getByRole('button', {name:'Eine Ebene zurück'}).click();
  await expect(page.getByRole('button', {name:'desktop-demo', exact:true})).toBeVisible();
});
test('invalid size leaves applied filters intact; no matches and reset', async ({page}) => {
  await scan(page);
  await page.getByRole('navigation', {name:'Navigation'}).getByRole('button', {name:'Duplikate', exact:true}).click();
  await page.getByLabel('Mindestgröße (Bytes)').fill('18446744073709551616');
  await page.getByRole('button', {name:'Filter anwenden'}).click();
  await expect(page.getByRole('alert')).toContainText('18446744073709551615');
  await page.getByLabel('Mindestgröße (Bytes)').fill('0');
  await page.getByLabel('Name oder Pfad').fill('no-such-file');
  await page.getByRole('button', {name:'Filter anwenden'}).click();
  await expect(page.getByRole('heading', {name:'Keine passenden Duplikate'})).toBeVisible();
  await page.getByRole('button', {name:'Zurücksetzen', exact:true}).click();
  await expect(page.getByRole('button', {name:'renamed.bin', exact:true})).toBeVisible();
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.screenshot({path:'/workspace/screenshots/duplicates-desktop.png', fullPage:true});
});
test('language, light appearance and resource preferences survive reload', async ({page}) => {
  await page.goto('/');
  await page.getByRole('button', {name:'Einstellungen', exact:true}).click();
  await page.locator('.settings-form').getByLabel('Sprache').selectOption('en');
  await page.getByLabel('Appearance').selectOption('light');
  await page.getByLabel('Scan workers').fill('2');
  await page.reload();
  await page.getByRole('button', {name:'Settings', exact:true}).click();
  await expect(page.getByLabel('Scan workers')).toHaveValue('2');
  await expect(page.locator('html')).toHaveAttribute('lang','en');
  await expect(page.locator('html')).toHaveAttribute('data-theme','light');
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.screenshot({path:'/workspace/screenshots/settings-light.png', fullPage:true});
});
test('host roots are rejected and previous analysis stays usable', async ({page}) => {
  await scan(page);
  await page.getByRole('navigation', {name:'Navigation'}).getByRole('button', {name:'Scan', exact:true}).click();
  await page.getByLabel('Scanverzeichnisse').fill('/home');
  await page.getByRole('button', {name:'Scan starten'}).click();
  await expect(page.getByRole('alert')).toContainText('Container-Testverzeichnisse');
  await page.getByRole('button', {name:'Treemap', exact:true}).click();
  await expect(page.getByRole('img', {name:'Treemap', exact:true})).toBeVisible();
});
test('narrow viewport has no horizontal page overflow and reachable details', async ({page}) => {
  await page.setViewportSize({width:520,height:900});
  await scan(page);
  await page.getByRole('button', {name:'desktop-demo', exact:true}).click();
  await page.getByRole('navigation', {name:'Navigation'}).getByRole('button', {name:'Duplikate', exact:true}).click();
  await page.getByRole('button', {name:'renamed.bin', exact:true}).click();
  await expect(page.getByText(root+'/backup/renamed.bin', {exact:true})).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(true);
  await page.evaluate(() => window.scrollTo(0, 0));
  await page.screenshot({path:'/workspace/screenshots/duplicates-narrow.png', fullPage:true});
});
test('active scan remains navigable and cancellation is stored', async ({page}) => {
  await page.goto('/');
  await page.getByRole('navigation', {name:'Navigation'}).getByRole('button', {name:'Scan', exact:true}).click();
  await page.getByLabel('Scanverzeichnisse').fill('/workspace/fixtures/desktop-large');
  await page.getByRole('button', {name:'Scan starten'}).click();
  await page.getByRole('button', {name:'Abbrechen', exact:true}).click();
  await page.getByRole('button', {name:'Einstellungen', exact:true}).click();
  await expect(page.getByRole('heading', {name:'Einstellungen', exact:true})).toBeVisible();
  await expect(page.getByRole('status')).toHaveText('Abgebrochen');
  await page.getByRole('navigation', {name:'Navigation'}).getByRole('button', {name:'Scan', exact:true}).click();
  await page.getByRole('button', {name:'Letzten Scan laden'}).click();
  await expect(page.getByRole('status')).toHaveText('Abgebrochen');
});

test('keyboard opens the aggregated Other scope and preserves it across tabs', async ({page}) => {
  await scan(page);
  await page.getByRole('button', {name:'desktop-demo', exact:true}).press('Enter');
  await page.getByRole('button', {name:'Weitere', exact:true}).press('Enter');
  await expect(page.getByRole('navigation', {name:'Breadcrumbs'})).toContainText('Weitere');
  await page.getByRole('navigation', {name:'Navigation'}).getByRole('button', {name:'Duplikate', exact:true}).click();
  await expect(page.getByRole('navigation', {name:'Breadcrumbs'})).toContainText('Weitere');
  await page.getByRole('button', {name:'Eine Ebene zurück'}).click();
  await expect(page.getByRole('navigation', {name:'Breadcrumbs'})).not.toContainText('Weitere');
});
