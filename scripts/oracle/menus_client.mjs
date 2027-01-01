// What the search of Odoo's client makes of clicks on the filters of its lists, for
// menus_odoo.py: before the first and after each the domain, and of each filter by a
// period what it offers, what of that is chosen, and how it is called then.
export default async function (lists) {
    const { SearchModel } = await load("@web/search/search_model");
    const all = [];
    for (const { model, arch, fields, context, domain } of lists) {
        const begin = async () => {
            const search = new SearchModel({ config: {} }, {});
            await search.load({ resModel: model, searchViewArch: arch, searchViewFields: fields, context, domain });
            return search;
        };
        const items = (search) => search.getSearchItems((item) => ["filter", "dateFilter"].includes(item.type));
        const state = (search) => {
            const called = search.facets.flatMap((facet) => facet.values.map(String));
            const periods = items(search).filter((item) => item.type === "dateFilter").map((item) => {
                const caption = item.description;
                const groups = Object.values(Object.groupBy(item.options, (option) => option.groupNumber));
                return [called.find((name) => name.startsWith(`${caption}: `)) || caption, item.isActive, groups.map((group) => group.map((option) => [String(option.description), option.isActive]))];
            });
            return { domain: search.domain, periods };
        };
        const names = items(await begin());
        const dates = names.filter((item) => item.type === "dateFilter");
        const periods = dates.map((item) => item.name);
        const options = dates[0]?.options.map((option) => option.id);
        const plain = names.find((item) => item.type === "filter").name;
        const ways = periods.flatMap((name, at) => [
            [[name, "month-1"], [periods[(at + 1) % periods.length], "first_quarter"]],
            [[name, "month"], [name, "month-2"], [plain], [name, "second_quarter"], [name, "month"]],
            [[name, "year-1"], [name, "year"], [name, "fourth_quarter"], [name, "year-1"], [name, "year-2"], [name, "fourth_quarter"]],
            [[name, "third_quarter"], [name, "year-2"], [name, "year"], [name, "year-2"]],
        ]);
        const went = [];
        for (const way of ways) {
            const search = await begin();
            const steps = [state(search)];
            for (const [name, period] of way) {
                const { id } = items(search).find((item) => item.name === name);
                period ? search.toggleDateFilter(id, period) : search.toggleSearchItem(id);
                steps.push(state(search));
            }
            went.push({ way, steps, periods, options });
        }
        all.push(went);
    }
    return all;
}
