"""Check the schedule with simulated time, independent of hardware evidence."""
import contextlib
import io
from pathlib import Path
import runpy
from unittest.mock import patch

probe = runpy.run_path(str(Path(__file__).parents[1] / 'scripts/hosting-probe.py'))['main']
for profile, count in [('charging', 31), ('unplugged', 31), ('charging-8h', 481)]:
    for success in (True, False):
        probe.__globals__['probe'] = lambda host, port: success
        with patch('sys.argv', ['probe', profile]), patch('builtins.input', return_value='http://192.168.1.2:8080'), \
                patch('time.sleep') as sleeps, patch('time.monotonic', return_value=0), \
                contextlib.redirect_stdout(io.StringIO()):
            assert probe() == int(not success)
            assert sleeps.call_count == count
            assert sleeps.call_args.args == ((count - 1) * 60,)
print('PASS charging and unplugged schedules, including 481 simulated probes')
