"""Programs over Odoo's own classes whose results the lowered Rust must share with Odoo."""
from odoo.fields import Command
from odoo.orm.domains import Domain, DomainCondition, OptimizationLevel
from odoo.tools import SQL, OrderedSet, Query
from odoo.tools.misc import StackMap


def attempt(make, *args):
    try:
        return make(*args)
    except (TypeError, ValueError, NotImplementedError, AssertionError) as e:
        return ['refused', str(e)]


A = Domain('a', '=', 1)
B = Domain('b.c', '!=', False)
C = Domain('d', '<', 3)


def case_domain_combined():
    return [
        A & B, A | B & C, (A | B) | C, ~(A & B), ~(A | C), ~~C, ~A, ~Domain('a', '<>', 1), Domain.TRUE & A, Domain.FALSE & A, Domain.TRUE | A, Domain.FALSE | A, A & A, A + [('z', '=', 1)], [('z', '=', 1)] + A, A + B,
        Domain.AND([]), Domain.OR([]), Domain.AND([[('z', '=', 1)], B, True]), Domain.OR([A, [], B]), Domain.OR([A, False]), list(A & B | C), bool(A), bool(Domain.TRUE), bool(Domain.FALSE), list(reversed(A & B)),
    ]


def case_domain_parsed():
    return [attempt(Domain, value) for value in (
        [], True, False, [('a', '=', 1)], [('a', '=', 1), '|', ('b', '=', 2), ('c', '=', 3)], ['!', ('a', '=', 1), ('b', '=', 2)], ['&', ('a', '=', 1)], ['|'], [5], 5, None, NotImplemented, [('a', 'is', 1)], [('', '=', 1)],
        [(1, '=', 1)], [(0, '=', 1)], [(2, '=', 1)], [(0.0, '=', True)], [('a', 'ILIKE', 'x')], [('a', 'in', (1, 2))], [('a', 'in', {1})], [('a', '=', None)], [('a', 'any', [('b', '=', 1)])], [('a', 'any!', [])], [['a', '=', 1]], [('a', '=')],
        (('a', '=', 1), ('b', '=', 1)), [A, '|', B, C], [A & B, C], ['x', A], [('a', 'not any!', [])],
    )]


def case_domain_values():
    return [
        attempt(Domain, True, '=', True), attempt(Domain, 1, '=', 2), Domain('a', 'any', A), Domain('a', 'any', [('b', '=', 1)], internal=True), Domain([('a', 'any', [('b', 'any!', [])])], internal=True),
        Domain('a', '=', SQL('x')), Domain('a', 'in', OrderedSet([2, 1])), attempt(lambda: A & [('z', '=', 1)]), attempt(lambda: A & 1),
        attempt(setattr_of, A), Domain.NEGATIVE_OPERATORS['not in'], sorted(Domain.NEGATIVE_OPERATORS), A._opt_level, Domain.TRUE._opt_level is OptimizationLevel.FULL,
    ]


def setattr_of(domain):
    domain.value = 1


def case_domain_equality():
    other = Domain('a', '=', 1)
    keys, items = {('x', 1): None}.keys(), {'x': 1}.items()
    return [
        A == other, A is other, A != other, A == B, (A & B) == (other & B), (A | B) == (A & B), hash(A) == hash(other), {A: 1, other: 2}, A in [B, other], Domain('a', 'in', [1]) == Domain('a', 'in', (1,)), Domain('a', '=', 1) == Domain('a', '=', 1.0),
        Domain('a', '=', 1) == Domain('a', '=', True), A == [('a', '=', 1)], Domain('a', 'in', keys) == Domain('a', 'in', items), Domain([]) is Domain.TRUE, Domain('a', 'in', OrderedSet([1])) == Domain('a', 'in', {1}),
    ]


def case_domain_conditions():
    domain = A & (B | ~C)
    seen = []

    def swap(condition):
        seen.append(condition.field_expr)
        return Domain.TRUE if condition.field_expr == 'd' else condition
    return [
        list(domain.iter_conditions()), domain.map_conditions(swap), seen, isinstance(A, DomainCondition), isinstance(domain, DomainCondition), type(domain).__name__, type(A).__name__, A.is_true(), Domain.TRUE.is_true(), Domain.FALSE.is_false(),
        attempt(A.map_conditions, lambda c: 1), domain.children[0] is A, domain.OPERATOR,
    ]


def case_sql():
    a, b = SQL('a = %s', 1), SQL('b IN %s AND c LIKE \'%%\'', (1, 2))
    return [
        a, b, a.code, b.params, SQL('%s OR %s', a, b), SQL('%(x)s < %(y)s OR %(x)s', x=a, y=3), SQL(' AND ').join([a, b, 5]), SQL(' , ').join([]), SQL(', ').join([a]) is a, SQL(' %s ', 9).join([a, b]), SQL('%s', a) == a, SQL(a), SQL(), bool(SQL()), bool(a),
        a == SQL('a = %s', 1), a == SQL('a = %s', 2), hash(a) == hash(SQL('a = %s', 1)), SQL.identifier('x'), SQL.identifier('x', 'y'), attempt(SQL.identifier, 'x"y'), SQL.identifier('a-b'), attempt(SQL, 'x %s'), attempt(SQL, 'x', 1), attempt(SQL, '%s', 1, 2), attempt(lambda: SQL('%s', 1, x=2)),
        SQL('x', to_flush='f').to_flush, SQL('%s %s', SQL('x', to_flush=['f', 'g']), 1, to_flush='h').to_flush, attempt(lambda: SQL(a, 1)), list(a),
    ]


def case_query():
    query = Query(None, 'account_move')
    empty = Query(None, 't', SQL('(SELECT 1)'))
    line = query.join('account_move', 'id', 'account_move_line', 'move_id', 'line_ids')
    tax = query.left_join(line, 'tax_line_id', 'account_tax', 'id', 'tax_line_id_with_a_name_that_is_longer_than_postgres_allows')
    query.add_where('"x" = %s', [1])
    query.add_where(SQL('y'))
    query.order = 'id DESC'
    query.limit = 5
    known = Query(None, 'res_partner')
    known.set_result_ids([3, 1])
    unordered = Query(None, 'res_partner')
    unordered.set_result_ids([3, 1], ordered=False)
    none = Query(None, 'res_partner')
    none.set_result_ids([])
    return [
        line, tax, query.select(), query.select('a', SQL('b')), query.subselect(), empty.select(), empty.subselect('x'), query.table, query.from_clause, query.where_clause, query.order, known.select(), known.subselect(), known.get_result_ids(), len(known), list(known), bool(known),
        unordered.select(), none.select(), none.subselect(), none.is_empty(), bool(none), known.is_empty(), attempt(query.join, 'nothing', 'id', 't', 'id', 'l'), attempt(query.add_table, 'account_move'), str(known), attempt(known.set_result_ids, [1]),
    ]


def case_commands():
    return [
        Command.create({'a': 1}), Command.update(3, {}), Command.delete(3), Command.unlink(3), Command.link(3), Command.clear(), Command.set([1, 2]), Command.CREATE, Command.SET == 6, Command(4), [c.name for c in Command], Command.create({})[0] == 0,
        (0, 0, {}) == Command.create({}), Command.LINK in (3, 4),
    ]


def case_ordered_set():
    s = OrderedSet([3, 1, 3, 2])
    t = OrderedSet((2, 5))
    u = s.copy()
    u.discard(9)
    u.add(9)
    u.update([1, 7])
    u |= {8}
    u -= {3}
    return [
        s, list(s | t), list(s & t), list(s - t), list(s ^ t), s == {1, 2, 3}, s == [3, 1, 2], {1, 2, 3} == s, s <= {1, 2, 3, 4}, s < s, s >= OrderedSet([1]), s.isdisjoint(t), 1 in s, len(s), bool(OrderedSet()), list(u), list(s), s.pop(), list(s), {1, 9} & s, [1] + list(s),
        list({5, 1} - s), attempt(hash_of, s),
    ]


def hash_of(value):
    return hash(value)


def case_stack_map():
    stack = StackMap({'a': 1, 'b': 1})
    stack.pushmap({'b': 2})
    stack.pushmap()
    stack['c'] = 3
    before = [stack['a'], stack['b'], stack['c'], stack.get('x', 0), 'b' in stack, 'x' in stack, len(stack), sorted(stack), str(stack), sorted(stack.items()), sorted(stack.values())]
    stack.update(d=4)
    popped = stack.popmap()
    try:
        stack['c']
    except KeyError:
        return [before, popped, stack.get('c'), dict(stack) == {'a': 1, 'b': 2}, bool(stack), bool(StackMap()), stack.pop('b'), stack.setdefault('z', 1), stack.setdefault('a', 7)]
