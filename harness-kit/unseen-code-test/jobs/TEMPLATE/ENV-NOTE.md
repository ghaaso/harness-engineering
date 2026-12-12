How to run commands on this machine: no network is available for installs; <the runtime and package manager of the job>
are in a Linux container. Run any install, build or test command with:

    {{IN_CONTAINER}} . '<command>'

for example '<command>' = '<the test command>'. It copies this folder (without node_modules, .venv and .git) into the
container and runs the command there, with the network off; nothing is copied back. The packages this project needs for
its tests are installed in the container; no other package can be installed. <one sentence on what the finished work is
checked by, for example: the build, then the tests.>

DONE
