// Renders resources/og/og-image.html to public/og-image.png. Run with `npm run og-image`.
import { fileURLToPath, pathToFileURL } from 'node:url';
import puppeteer from 'puppeteer';

const template = fileURLToPath(new URL('../resources/og/og-image.html', import.meta.url));
const output = fileURLToPath(new URL('../public/og-image.png', import.meta.url));

const browser = await puppeteer.launch();

try {
    const page = await browser.newPage();
    await page.setViewport({ width: 1200, height: 630, deviceScaleFactor: 2 });
    await page.goto(pathToFileURL(template).href, { waitUntil: 'networkidle0' });
    await page.evaluate(() => document.fonts.ready);

    const card = await page.$('#og');
    await card.screenshot({ path: output });

    console.log(`Wrote ${output}`);
} finally {
    await browser.close();
}
