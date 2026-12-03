import {test, expect, type Page} from '@playwright/test';
const root = '/workspace/fixtures/desktop-demo';
test.beforeEach(async ({request}) => {
  await request.post('/__test__/invoke',{data:{command:'reset',args:{}}});
  await request.post('/__test__/invoke',{data:{command:'explorer_columns',args:{columns:{allocated:true,files:true,directories:true,share:true}}}});
});
async function start(page: Page) {
  await page.goto('/');
  await page.getByLabel('Scanverzeichnisse',{exact:true}).fill(root);
  await page.getByRole('button',{name:'Scan starten'}).click();
  await expect(page.getByRole('heading',{name:'Dein Dateibestand im Überblick'})).toBeVisible();
  await page.getByRole('navigation',{name:'Navigation'}).getByRole('button',{name:'Speicherexplorer',exact:true}).click();
  await expect(page.locator('.storage-page .metrics')).toBeVisible();
}
test('sources are explicitly selected and scan options are applied before hashing',async ({page,request}) => {
  await page.goto('/');
  await page.getByLabel('Scanverzeichnisse',{exact:true}).fill(root);
  await page.getByRole('button',{name:'Quellen anzeigen / aktualisieren'}).click();
  await expect(page.locator('.source-list')).toContainText('/opt/fixtures');
  await expect(page.locator('.source-list input:checked')).toHaveCount(0);
  await page.locator('.source-list input[type=checkbox]').first().check();
  await page.getByRole('button',{name:'Ausgewählte Pfade hinzufügen',exact:true}).click();
  await expect(page.getByLabel('Scanverzeichnisse',{exact:true})).toHaveValue(new RegExp(root));
  await expect(page.getByLabel('Scanverzeichnisse',{exact:true})).toHaveValue(/\/opt\/fixtures/);
  await page.getByLabel('Scanverzeichnisse',{exact:true}).fill(root);
  await page.getByLabel('Ausschlüsse',{exact:true}).fill(root+'/photos');
  await page.getByLabel('Hash-Mindestgröße (Bytes)',{exact:true}).fill('1000000');
  await page.getByRole('checkbox',{name:'Hardlink-Aliase bei Duplikatsuche auslassen'}).check();
  await page.getByRole('button',{name:'Scan starten'}).click();
  await expect(page.getByRole('heading',{name:'Dein Dateibestand im Überblick'})).toBeVisible();
  const response = await request.post('/__test__/invoke',{data:{command:'explorer_view',args:{options:{}}}});
  const {value} = await response.json();
  expect(value.settings.min_duplicate_size).toBe('1000000');
  expect(value.settings.ignore_hardlink_aliases).toBe(true);
  expect(value.directory.node.file_count).toBe('30');
  expect(value.tree.some((e: {node:{label:string}}) => e.node.label === 'photos')).toBe(false);
});
test('general search finds a unique file and keeps drafts when changing pages',async ({page}) => {
  await start(page);
  const storage = page.locator('.storage-page');
  await storage.getByRole('tab',{name:'Alle Dateien suchen',exact:true}).click();
  await storage.getByLabel('Suchtext für alle Dateien',{exact:true}).fill('unique');
  await storage.getByLabel('Wildcard im Dateinamen',{exact:true}).fill('*.DAT');
  await storage.getByLabel('Dateisuche bis (Bytes)',{exact:true}).fill('10000');
  await storage.getByRole('button',{name:'Dateien suchen',exact:true}).click();
  await expect(storage.locator('.storage-table tbody tr')).toHaveCount(1);
  await expect(storage.locator('.storage-table')).toContainText('unique.dat');
  await page.getByRole('navigation',{name:'Navigation'}).getByRole('button',{name:'Duplikate',exact:true}).click();
  await page.getByRole('navigation',{name:'Navigation'}).getByRole('button',{name:'Speicherexplorer',exact:true}).click();
  await expect(storage.getByLabel('Wildcard im Dateinamen',{exact:true})).toHaveValue('*.DAT');
  await page.screenshot({path:'/workspace/screenshots/storage-search.png',fullPage:true});
  await storage.getByRole('button',{name:'unique.dat',exact:true}).click();
  await expect(page.getByRole('navigation',{name:'Breadcrumbs'})).toContainText('downloads');
});
test('tree, global ranking, statistics drilldown and shared column preferences',async ({page,request}) => {
  await start(page);
  const storage = page.locator('.storage-page');
  await storage.getByRole('tab',{name:'Baum',exact:true}).click();
  await storage.getByRole('button',{name:'Aufklappen desktop-demo',exact:true}).click();
  await expect(storage.locator('.storage-table')).toContainText('downloads');
  await storage.getByRole('tab',{name:'Größte Dateien',exact:true}).click();
  await expect(storage.locator('.storage-table tbody tr').first()).toContainText(/(copy|landscape)\.raw/);
  await storage.getByRole('tab',{name:'Dateitypen',exact:true}).click();
  await expect(storage.getByRole('img',{name:'Speicheranteile'})).toBeVisible();
  await storage.getByRole('button',{name:'Dokumente',exact:true}).click();
  await expect(storage.locator('.storage-table')).toContainText('notes.md');
  await expect(storage.locator('.storage-table')).not.toContainText('landscape.raw');
  await storage.locator('.storage-toolbar').getByLabel('Belegt',{exact:true}).uncheck();
  await expect(storage.locator('.storage-table thead')).not.toContainText('Belegt');
  const response = await request.post('/__test__/invoke',{data:{command:'explorer_columns',args:{}}});
  expect((await response.json()).value.allocated).toBe(false);
  await storage.getByRole('tab',{name:'Dateialter',exact:true}).click();
  await expect(storage.locator('.statistics')).toContainText('0 bis unter 30 Tage');
  await page.screenshot({path:'/workspace/screenshots/storage-statistics.png',fullPage:true});
});
test('storage views remain usable on a narrow light screen and in English',async ({page}) => {
  await page.setViewportSize({width:390,height:844});
  await start(page);
  await page.getByRole('button',{name:'Einstellungen',exact:true}).click();
  await page.getByLabel('Darstellung').selectOption('light');
  await page.locator('.settings-form').getByLabel('Sprache').selectOption('en');
  await page.getByRole('navigation',{name:'Navigation'}).getByRole('button',{name:'Storage explorer',exact:true}).click();
  await expect(page.getByRole('heading',{name:'Storage explorer',exact:true})).toBeVisible();
  await page.locator('.storage-page').getByRole('tab',{name:'File types',exact:true}).click();
  await page.screenshot({path:'/workspace/screenshots/storage-mobile-light.png',fullPage:true});
  const overflow = await page.evaluate(() => ({width:window.innerWidth,scroll:document.documentElement.scrollWidth,
    elements:[...document.querySelectorAll('body *')].filter(e => e.getBoundingClientRect().right > window.innerWidth+1).slice(0,12).map(e => ({tag:e.tagName,class:e.className,right:e.getBoundingClientRect().right}))}));
  expect(overflow.scroll,JSON.stringify(overflow)).toBeLessThanOrEqual(overflow.width);
});
