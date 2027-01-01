// What the client offers in a filter by a period, for export_periods.py: for each month in
// which somebody asks the options, and how it writes a month, a quarter and a year.
//
// A year is where the options say which one from now, a part of a year where they say which
// months it has. That the months of an option do not hang on the day or the year is tried.
export default async function () {
    const { SearchArchParser } = await load("@web/search/search_arch_parser");
    const { constructDateDomain, getPeriodOptions, toGeneratorId } = await load("@web/search/utils/dates");
    const fields = { day: { type: "date", string: "Day" } };
    const { preSearchItems } = new SearchArchParser({ arch: `<search><filter name="day" date="day"/></search>` }, fields).parse();
    const item = { ...preSearchItems[0][0], domain: [] };
    const at = (year, month, day) => luxon.DateTime.local(year, month, day);
    const range = (now, chosen) => {
        const { domain, description } = constructDateDomain(now, item, chosen);
        const [, [, , from], [, , to]] = domain.toList({});
        return { from: luxon.DateTime.fromISO(from), to: luxon.DateTime.fromISO(to), description };
    };
    const offered = (now) => {
        const all = getPeriodOptions(now, item.optionsParams);
        return all.map(({ id, granularity, groupNumber, defaultYearId }) => {
            if (granularity === "year") {
                const { from, to } = range(now, [id]);
                if (from.ordinal !== 1 || to.month !== 12 || to.day !== 31 || from.year !== to.year) {
                    throw new Error(id);
                }
                return [id, granularity, groupNumber, from.year - now.year];
            }
            const { from, to } = range(now, [id, toGeneratorId("year", 0)]);
            if (from.day !== 1 || to.day !== to.daysInMonth || from.year !== now.year || to.year !== now.year) {
                throw new Error(id);
            }
            return [id, granularity, groupNumber, from.month, to.month, defaultYearId];
        });
    };
    const months = [];
    for (let month = 1; month <= 12; month++) {
        const all = offered(at(2023, month, 1));
        for (const now of [at(2023, month, 28), at(2024, month, 1).endOf("month"), at(2100, month, 1).endOf("month")]) {
            if (JSON.stringify(offered(now)) !== JSON.stringify(all)) {
                throw new Error(`the options on ${now}`);
            }
        }
        months.push(all);
    }
    // A year whose digits are all there is, and where it stands.
    const names = {};
    const written = (now, id) => range(now, [id, "year"]).description;
    const digits = [1234, 5678, 9012].map((year) => range(at(year, 1, 1), ["year"]).description).join("");
    const year = range(at(2023, 1, 1), ["year"]).description;
    for (let month = 1; month <= 12; month++) {
        names[month] = [getPeriodOptions(at(2023, month, 1), item.optionsParams).find(({ id }) => id === "month").description, written(at(2023, month, 1), "month").replace(year, "{}")];
    }
    for (const { id, granularity, description } of getPeriodOptions(at(2023, 1, 1), item.optionsParams)) {
        if (granularity === "quarter") {
            names[id] = [description.toString(), written(at(2023, 1, 1), id).replace(year, "{}")];
        }
    }
    return { months, digits: [...digits], names };
}
