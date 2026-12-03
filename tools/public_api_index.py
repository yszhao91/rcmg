"""读取编译器生成的 Rustdoc 导航，不用词法声明数冒充算法数量。"""
import argparse
from hashlib import sha256
from html.parser import HTMLParser
import json
from pathlib import Path
import re


class PublicItems(HTMLParser):
    """只接受 all.html 中已生成的公开条目链接；不扫描或推断 Rust 可见性。"""
    def __init__(self):
        super().__init__()
        self.rows = {}
        self.current = None

    def handle_starttag(self, tag, attributes):
        href = dict(attributes).get('href', '')
        match = re.fullmatch(r'((?:[a-zA-Z0-9_]+/)*)(struct|enum|trait|type|fn|constant|union|macro)\.([^/]+)\.html', href)
        if tag == 'a' and match:
            self.current = {'id': href, 'kind': match[2], 'name': '', 'group': match[1].strip('/') or 'root'}

    def handle_data(self, text):
        if self.current is not None:
            self.current['name'] += text

    def handle_endtag(self, tag):
        if tag == 'a' and self.current is not None:
            row = self.current
            if row['id'] in self.rows or not row['name']:
                raise ValueError('Invalid or duplicate Rustdoc public path')
            self.rows[row['id']] = row
            self.current = None


def generate(source, output):
    raw = source.read_bytes()
    if len(raw) > 16 * 1024 * 1024:
        raise ValueError('Rustdoc navigation exceeds 16MiB budget')
    parser = PublicItems()
    parser.feed(raw.decode('utf-8'))
    if not parser.rows:
        raise ValueError('No compiler-documented public items; do not publish an empty map')
    data = {'source': 'api/rcmg/all.html', 'source_sha256': sha256(raw).hexdigest(),
            'scope': 'Compiler-documented public paths for the rustdoc build, including aliases, errors and helpers. Not an algorithm count; methods remain on type pages.',
            'items': list(parser.rows.values())}
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(json.dumps(data, ensure_ascii=False, separators=(',', ':')) + '\n', encoding='utf-8')
    return data


if __name__ == '__main__':
    cli = argparse.ArgumentParser(description=__doc__)
    cli.add_argument('--source', type=Path, required=True)
    cli.add_argument('--output', type=Path, required=True)
    cli.add_argument('--catalog', type=Path)
    args = cli.parse_args()
    data = generate(args.source, args.output)
    if args.catalog:
        paths = {row['id'] for row in data['items']}
        for entry in json.loads(args.catalog.read_text(encoding='utf-8'))['examples']:
            if not set(entry.get('rustdoc_paths', [])).issubset(paths):
                raise ValueError(f"{entry['id']}: public Rustdoc path missing")
    print(json.dumps({'documented_public_paths': len(data['items']), 'source_sha256': data['source_sha256']}))
