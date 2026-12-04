"""问题导航复用唯一模块和示例目录；交叠分类不累计为覆盖数量。"""


def validate_problem_groups(data):
    """允许一个模块服务多个问题，拒绝漏模块、重复成员和无来源的分类。"""
    modules = {group['id'] for group in data['capability_groups']}
    groups = data['problem_groups']
    identifiers = [group['id'] for group in groups]
    if not groups or len(identifiers) != len(set(identifiers)):
        raise ValueError('问题分类为空或 id 重复')
    covered = set()
    for group in groups:
        if not all(isinstance(group.get(key), str) and group[key].strip()
                   for key in ('id', 'title', 'title_en', 'description', 'description_en')):
            raise ValueError('问题分类缺少中英文说明')
        members = group['module_ids']
        if (not members or len(members) != len(set(members))
                or not set(members).issubset(modules)):
            raise ValueError('问题分类成员为空、重复或未知')
        covered.update(members)
    if covered != modules:
        raise ValueError('问题分类遗漏原模块：' + ', '.join(sorted(modules - covered)))
    validate_navigation_groups(data)


def validate_navigation_groups(data):
    """阅读目录每个入口仅归类一次；交叉问题索引不能取代唯一导航归属。"""
    groups = data['navigation_groups']
    ids = [group['id'] for group in groups]
    if not groups or len(ids) != len(set(ids)):
        raise ValueError('示例导航分类为空或重复')
    for group in groups:
        if not all(isinstance(group.get(key), str) and group[key].strip()
                   for key in ('id', 'title', 'title_en', 'description', 'description_en')):
            raise ValueError('示例导航分类缺少中英文说明')
    assigned = {entry.get('navigation_group') for entry in data['examples']}
    if assigned != set(ids):
        raise ValueError('示例导航存在未归类、未知分类或空分类')
    workflows = [entry for entry in data['examples'] if entry.get('presentation_tier') == 'workflow']
    orders = [entry.get('showcase_order') for entry in workflows]
    if not workflows or any(type(order) is not int or order < 0 for order in orders) or len(orders) != len(set(orders)):
        raise ValueError('综合工作流顺序缺失或重复')
    for entry in data['examples']:
        if entry.get('presentation_tier') not in (None, 'workflow'):
            raise ValueError('未知演示分层：' + entry['id'])
        if entry.get('presentation_tier') == 'workflow' and entry['kind'] != 'web_lab':
            raise ValueError('源码样例不能伪装成综合交互工作流')


def render_problem_groups(data):
    """只生成可检索导航；阶段状态继续由 examples.checks 负责。"""
    lines = ['', '## 按问题查找 / Browse by task', '',
             '同一模块可以服务多个问题；下表不累加示例或算法覆盖率。'
             '分类关联已有入口，不表示这些入口已经完成 Web 适配。', '',
             '| 问题 / Task | 范围 / Scope | 原模块 / Owners | 直接示例 / Examples |',
             '| --- | --- | --- | --- |']
    for group in data['problem_groups']:
        members = set(group['module_ids'])
        examples = [entry['id'] for entry in data['examples'] if members.intersection(entry['modules'])]
        lines.append(f"| {group['title']} / {group['title_en']} | {group['description']} | "
                     + ', '.join(f'`{name}`' for name in group['module_ids']) + ' | '
                     + (', '.join(f'`{name}`' for name in examples) or '待补 / Missing') + ' |')
    return lines
