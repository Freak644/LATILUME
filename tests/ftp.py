"""External standard-library client against only the disposable Rust test listener."""
import concurrent.futures
import ftplib
import hashlib
import io
import json
import os
import sys

cfg = json.loads(os.environ.pop('FTP_TEST_CONFIG'))
assert cfg['ip'] == '127.0.0.31'
mode = sys.argv[1]
data = bytes(range(256)) * 32769


def connect():
    client = ftplib.FTP(timeout=6)
    client.connect(cfg['ip'], cfg['port'])
    return client


def authenticated():
    client = connect()
    client.login(cfg['user'], cfg['password'])
    return client


def denied(fn):
    try:
        fn()
    except (ftplib.error_perm, ftplib.error_temp):
        return
    raise AssertionError('Operation should be denied')


def download(name, offset=0):
    digest = hashlib.sha256()
    with authenticated() as other:
        other.retrbinary('RETR ' + name, digest.update, rest=offset or None)
    assert digest.digest() == hashlib.sha256(data[offset:]).digest()


def interrupt(name):
    stream = ftp.transfercmd('STOR ' + name)
    stream.sendall(data[:65536])
    try:
        assert stream.recv(1) == b''
    except ConnectionResetError:
        pass
    stream.close()


if mode == 'write':
    with connect() as guest:
        denied(guest.pwd)
        denied(guest.login)
        denied(lambda: guest.login(cfg['user'], 'wrong'))
    with authenticated() as ftp:
        denied(lambda: ftp.cwd('..'))
        denied(lambda: ftp.cwd('outside'))
        denied(lambda: ftp.sendcmd('PORT 127,0,0,1,5,6'))
        ftp.mkd('nested')
        ftp.cwd('nested')
        ftp.storbinary('STOR input', io.BytesIO(data))
        ftp.rename('input', 'output')
        assert 'output' in ftp.nlst()
        assert list(ftp.mlsd())[0][0] == 'output'
        with authenticated() as a, authenticated() as b:
            denied(connect)
            assert a.pwd() == b.pwd() == '/'
        with concurrent.futures.ThreadPoolExecutor(2) as pool:
            list(pool.map(lambda offset: download('nested/output', offset), [0, 513]))
        ftp.delete('output')
        ftp.cwd('/')
        ftp.rmd('nested')
        ftp.mkd('disconnect')
        interrupt('aborted')
elif mode == 'readonly':
    with authenticated() as ftp:
        assert 'disconnect' in ftp.nlst()
        denied(lambda: ftp.mkd('wrong'))
        denied(lambda: ftp.rmd('disconnect'))
        denied(lambda: ftp.storbinary('STOR denied', io.BytesIO(data)))
elif mode == 'stop':
    with authenticated() as ftp:
        interrupt('recover')
else:
    with authenticated() as ftp:
        offset = ftp.size('recover')
        assert 0 < offset <= 65536
        ftp.storbinary('STOR recover', io.BytesIO(data[offset:]), rest=offset)
        download('recover')
