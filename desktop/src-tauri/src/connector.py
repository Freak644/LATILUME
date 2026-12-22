"""Single-operation Ubuntu connector. The request is supplied on stdin."""
import base64
import contextlib
import ftplib
import hashlib
import json
import os
from pathlib import Path
import ssl
import subprocess
import sys
import tempfile
import uuid

import paramiko


def safe(value):
    if not value or any(ord(c) < 32 or c == '\x7f' for c in value):
        raise ValueError()
    return value


def leaf(name):
    if '/' in safe(name) or '\\' in name or name in ('.', '..'):
        raise ValueError()
    return name


def fingerprint(key):
    digest = hashlib.sha256(key.asbytes()).digest()
    return 'SHA256:' + base64.b64encode(digest).decode().rstrip('=')


class Pinned(paramiko.MissingHostKeyPolicy):
    def __init__(self, pin):
        self.pin = pin

    def missing_host_key(self, client, hostname, key):
        if fingerprint(key) != self.pin:
            raise PermissionError('Host identity mismatch')


@contextlib.contextmanager
def connect(q):
    protocol = q['protocol']
    host = safe(q['host'])
    port = int(q['port'])
    user = safe(q['user'])
    password = safe(q['password'])
    if protocol == 'SFTP':
        with paramiko.SSHClient() as client:
            client.set_missing_host_key_policy(Pinned(safe(q['pin'])))
            client.connect(host, port, username=user, password=password,
                           look_for_keys=False, allow_agent=False, timeout=12,
                           auth_timeout=12, banner_timeout=12)
            with client.open_sftp() as server:
                server.get_channel().settimeout(30)
                yield server
    else:
        if protocol == 'FTPS':
            server = ftplib.FTP_TLS(context=ssl.create_default_context())
        elif protocol == 'FTP' and q.get('legacy') is True:
            server = ftplib.FTP()
        else:
            raise PermissionError()
        with contextlib.closing(server):
            server.connect(host, port, timeout=15)
            server.login(user, password)
            if protocol == 'FTPS':
                server.prot_p()
            yield server


def choose(saving):
    args = ['zenity', '--file-selection']
    if saving:
        args.extend(['--save', '--title=Save as a new file'])
    value = subprocess.check_output(args).decode().removesuffix('\n')
    return Path(safe(value))


def execute(q, picker=choose):
    path = safe(q['path'])
    if not path.startswith('/') or '..' in path.split('/'):
        raise ValueError()
    prefix = path.rstrip('/') + '/'
    op = q['op']
    local = picker(op == 'download') if op in ('upload', 'download') else None
    sftp = q['protocol'] == 'SFTP'
    with connect(q) as server:
        def listing():
            items = server.listdir(path) if sftp else (
                n for n, meta in server.mlsd(path) if meta.get('type') not in ('cdir', 'pdir'))
            return sorted(leaf(name) for name in items if name not in ('.', '..'))

        if op == 'list':
            return listing()
        name = leaf(q['name'])
        target = prefix + name
        if op == 'rename':
            new = leaf(q['new'])
            if new in listing():
                raise FileExistsError()
            server.rename(target, prefix + new)
        elif op == 'download':
            with tempfile.NamedTemporaryFile(dir=local.parent, delete=False) as output:
                try:
                    if sftp:
                        server.getfo(target, output)
                    else:
                        server.retrbinary('RETR ' + target, output.write)
                    output.flush()
                    os.fsync(output.fileno())
                    os.link(output.name, local)
                finally:
                    os.unlink(output.name)
        elif op == 'upload':
            if name in listing() or not local.is_file():
                raise FileExistsError()
            temp = prefix + '.latilume-' + uuid.uuid4().hex
            try:
                with local.open('rb') as source:
                    if sftp:
                        server.putfo(source, temp, confirm=True)
                    else:
                        server.storbinary('STOR ' + temp, source)
                if name in listing():
                    raise FileExistsError()
                server.rename(temp, target)
            except Exception:
                with contextlib.suppress(Exception):
                    server.remove(temp) if sftp else server.delete(temp)
                raise
        else:
            raise ValueError()
        return listing()


if __name__ == '__main__':
    try:
        print(json.dumps({'items': execute(json.load(sys.stdin))}))
    except FileExistsError:
        print(json.dumps({'error': 'Choose a new file name. Overwrite is disabled.'}))
    except Exception:
        print(json.dumps({'error': 'Operation failed. Verify server identity, access, path and protocol.'}))
