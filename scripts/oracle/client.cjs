// Odoo's web client without its server: reads what is to be done from stdin, as JSON, and
// writes what the client made of it to stdout.
//
// usage: node client.cjs <odoo checkout> <work.mjs>
//
// Stdin is a list of sessions, each with the context of a user (`lang`, `tz`, `uid`), what
// the server says of the language (`translations`), and what the work is given. The work is
// the function that `work.mjs` exports: it runs in a browser, in which the client has
// started its service for languages, and `load` gives a module of the client, as
// `@web/search/search_model`. Needs Playwright with its Chromium.
const fs = require("node:fs");
const { chromium } = require("playwright");

const [odoo, work] = process.argv.slice(2);
const web = `${odoo}/addons/web/static`;

async function session(browser, { user, translations, given }) {
    const context = await browser.newContext({ timezoneId: user.tz || "UTC" });
    const page = await context.newPage();
    const failed = new Promise((_, reject) => page.on("pageerror", reject));
    await page.route("**/*", (route) => {
        const path = new URL(route.request().url()).pathname;
        const answer = (body, contentType = "text/javascript") => route.fulfill({ body, contentType });
        if (path === "/") {
            const imports = { "@web/": "/src/", "@odoo/owl": "/owl" };
            const info = { user_context: user, user_companies: false, uid: user.uid };
            return answer(
                `<script>var odoo = { debug: "", loader: { modules: new Map() }, __session_info__: ${JSON.stringify(info)} };</script>
                <script type="importmap">${JSON.stringify({ imports })}</script>
                <script src="/lib/luxon/luxon.js"></script><script src="/lib/owl/owl.js"></script>`,
                "text/html"
            );
        }
        if (path === "/owl") {
            return page.evaluate(() => Object.keys(window.owl)).then((names) => answer(names.map((name) => `export const ${name} = window.owl.${name};`).join("\n")));
        }
        if (path === "/web/webclient/translations") {
            return answer(JSON.stringify(translations), "application/json");
        }
        if (path === "/work") {
            return answer(fs.readFileSync(work));
        }
        const file = [`${web}${path}`, `${web}${path}.js`].find((file) => fs.existsSync(file) && fs.statSync(file).isFile());
        return file ? answer(fs.readFileSync(file)) : route.fulfill({ status: 404 });
    });
    await page.goto("http://odoo.test/");
    const done = page.evaluate(async (given) => {
        window.load = (name) => import(name.replace("@web/", "/src/") + ".js");
        const { localizationService } = await load("@web/core/l10n/localization_service");
        await localizationService.start();
        return (await import("/work")).default(given);
    }, given);
    const result = await Promise.race([done, failed]);
    await context.close();
    return result;
}

(async () => {
    const browser = await chromium.launch();
    try {
        const results = [];
        for (const of of JSON.parse(fs.readFileSync(0, "utf8"))) {
            results.push(await session(browser, of));
        }
        process.stdout.write(JSON.stringify(results));
    } finally {
        await browser.close();
    }
})().catch((error) => {
    console.error(error);
    process.exit(1);
});
