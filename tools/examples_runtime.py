"""校验示例消费者配置；能力归属仍由 Rust 登记负责，运行由契约测试负责。"""
import re


def validate_runtime(data, root):
    """只检查已声明入口与原分派的一致性，不从文件数量推断算法完成度。"""
    source = (root / 'examples/showcase/src/cases/routing.rs').read_text(encoding='utf-8')
    dispatched = set(re.findall(r'^\s*"([a-z0-9-]+)"\s*=>', source, re.M))
    # 读取同一SDK登记，不复制第二份ID表；结构后端ID不能冒充能力ID。
    registry=(root/'src/architecture/capability/registry.rs').read_text(encoding='utf-8')
    registered=set(re.findall(r'owns\(Capability::([A-Za-z0-9_]+)\s*,',registry))
    if not registered:
        raise ValueError('No SDK capability ownership registrations found')
    configured = set()
    ffi_configured = set()
    for entry in data['examples']:
        ids = entry.get('capability_ids', [])
        if (len(ids) != len(set(ids)) or not all(isinstance(id, str) and id for id in ids)
                or not set(ids)<=registered):
            raise ValueError(f"Invalid capability links: {entry['id']}")
        runtime = entry.get('runtime')
        if not runtime:
            continue
        if runtime.get('kind') == 'ffi':
            # 正式出站API与showcase JSON分派分开，不能为增加独立预设页伪装Native case。
            case = runtime.get('case_id')
            presets = runtime.get('presets')
            if (entry['kind'] != 'web_lab' or not isinstance(case, str)
                    or not re.fullmatch(r'[a-z0-9-]+', case) or case in ffi_configured
                    or entry.get('entry_selector') != case
                    or runtime.get('api') not in entry.get('javascript_exports', [])
                    or runtime.get('execution') not in ('sync', 'worker')
                    or not isinstance(presets, dict) or not presets
                    or not all(isinstance(p, dict) for p in presets.values())):
                raise ValueError(f"Invalid formal FFI runtime: {entry['id']}")
            ffi_configured.add(case)
            continue
        if runtime.get('kind') != 'showcase' or entry['kind'] != 'web_lab':
            raise ValueError(f"Unknown example runtime: {entry['id']}")
        case = runtime['case_id']
        if case in configured or case not in dispatched:
            raise ValueError(f'Duplicate or missing Rust example: {case}')
        configured.add(case)
        if entry.get('entry_selector') != case or not ids:
            raise ValueError(f'Missing example selector/capability: {case}')
        presets = runtime['presets']
        if not isinstance(presets, dict) or not presets or not all(isinstance(p, dict) for p in presets.values()):
            raise ValueError(f'Invalid presets: {case}')
        if "'<JSON>'" not in entry.get('rust_command', ''):
            raise ValueError(f'Missing native command: {case}')
    if configured != dispatched:
        raise ValueError(f'Rust examples omitted from catalog: {sorted(dispatched - configured)}')
