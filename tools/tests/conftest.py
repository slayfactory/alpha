"""pytest config of tools/tests: the `serial` marker (tools/portable-workflow/bin/land_pytest.py runs the marked tests in a second, serial pass;
the rest runs in parallel with `-n auto`). A test that fails only in parallel (shared global state) gets @pytest.mark.serial - it is never dropped."""


def pytest_configure(config):
    config.addinivalue_line("markers", "serial: runs alone, outside the xdist workers (land_pytest.py second pass)")
