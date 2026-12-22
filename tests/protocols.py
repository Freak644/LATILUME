"""Disposable loopback-only SFTP, explicit FTPS and opt-in FTP integrations."""
import contextlib
import logging
import os
from pathlib import Path
import secrets
import socket
import ssl
import subprocess
import sys
import tempfile
import threading
from unittest.mock import patch

import paramiko
from pyftpdlib.authorizers import DummyAuthorizer
from pyftpdlib.handlers import FTPHandler, TLS_FTPHandler
from pyftpdlib.servers import FTPServer
from pyftpdlib.ioloop import IOLoop

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'desktop/src-tauri/src'))
import connector

logging.disable(logging.CRITICAL)
host = '127.0.0.1'
password = secrets.token_urlsafe()
key = paramiko.RSAKey.generate(2048)


class Account(paramiko.ServerInterface):
    def check_auth_password(self, username, supplied):
        return paramiko.AUTH_SUCCESSFUL if supplied == password else paramiko.AUTH_FAILED

    def check_channel_request(self, kind, chanid):
        return paramiko.OPEN_SUCCEEDED if kind == 'session' else paramiko.OPEN_FAILED_ADMINISTRATIVELY_PROHIBITED


class Files(paramiko.SFTPServerInterface):
    def file(self, path):
        return remote / connector.leaf(path.lstrip('/'))

    def list_folder(self, path):
        return [paramiko.SFTPAttributes.from_stat(f.stat(), f.name) for f in remote.iterdir()]

    def stat(self, path):
        return paramiko.SFTPAttributes.from_stat(self.file(path).stat())

    def open(self, path, flags, attr):
        handle = paramiko.SFTPHandle(flags)
        if flags & os.O_WRONLY:
            handle.writefile = self.file(path).open('wb')
        else:
            handle.readfile = self.file(path).open('rb')
        return handle

    def rename(self, oldpath, newpath):
        self.file(oldpath).rename(self.file(newpath))
        return paramiko.SFTP_OK


def ssh(listener):
    while True:
        try:
            sock, _ = listener.accept()
        except OSError:
            break
        with paramiko.Transport(sock) as server:
            server.add_server_key(key)
            server.set_subsystem_handler('sftp', paramiko.SFTPServer, Files)
            server.start_server(server=Account())
            channel = server.accept(10)
            if channel:
                server.join(15)


@contextlib.contextmanager
def ftp(tls):
    class Handler(TLS_FTPHandler if tls else FTPHandler):
        certfile = str(cert)
        keyfile = str(private)
        tls_control_required = tls
        tls_data_required = tls
        authorizer = DummyAuthorizer()
    Handler.authorizer.add_user('fixture', password, str(remote), perm='elradfmw')
    server = FTPServer((host, 0), Handler, ioloop=IOLoop())
    thread = threading.Thread(target=server.serve_forever, args=(0.1,), daemon=True)
    thread.start()
    try:
        yield server.socket.getsockname()[1]
    finally:
        server.close_all()
        thread.join(2)


def exercise(protocol, port):
    q = dict(protocol=protocol, port=port, host=host, user='fixture', password=password,
             path='/', name='file', new='renamed', pin=connector.fingerprint(key))

    def run(op, **extra):
        return connector.execute({**q, 'op': op, **extra}, lambda saving: local / (protocol if saving else 'input'))

    try:
        run('list', pin='SHA256:wrong')
    except (PermissionError, ssl.SSLCertVerificationError):
        pass
    else:
        raise AssertionError('Missing trust or consent was accepted')
    q['legacy'] = protocol == 'FTP'
    context = ssl.create_default_context(cafile=str(cert))
    with patch('connector.ssl.create_default_context', return_value=context):
        assert run('list') == []
        assert run('upload') == ['file']
        assert run('rename') == ['renamed']
        run('download', name='renamed')
        assert (local / protocol).read_bytes() == (local / 'input').read_bytes()
        (remote / 'renamed').unlink()
    print(protocol, 'PASS')


if __name__ == '__main__':
    with tempfile.TemporaryDirectory() as directory:
        local = Path(directory)
        remote = local / 'remote'
        remote.mkdir()
        (local / 'input').write_bytes(os.urandom(131073))
        cert, private = local / 'cert', local / 'private'
        subprocess.run(['openssl', 'req', '-x509', '-newkey', 'rsa:2048', '-nodes',
                        '-subj', '/CN=localhost', '-addext', 'subjectAltName=IP:' + host,
                        '-days', '1', '-out', str(cert), '-keyout', str(private)],
                       stderr=subprocess.DEVNULL, check=True)
        with socket.create_server((host, 0)) as listener:
            threading.Thread(target=ssh, args=(listener,), daemon=True).start()
            exercise('SFTP', listener.getsockname()[1])
        with ftp(True) as port:
            exercise('FTPS', port)
        with ftp(False) as port:
            exercise('FTP', port)
