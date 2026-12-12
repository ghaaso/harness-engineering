How to run commands on this machine: no network is available for installs; Node 16 and yarn 1 for this project are in a
Linux container. Run any install, build or test command with:

    {{IN_CONTAINER}} . '<command>'

for example '<command>' = 'node_modules/.bin/jest'. It copies this folder (without node_modules, .venv and .git) into the container and
runs the command there, with the network off; nothing is copied back. The packages this project needs for its tests are installed in the container's node_modules; no other package can be installed, and yarn cannot change yarn.lock without the network: a change to package.json dependencies must be matched by editing yarn.lock by hand. The finished work is checked in the container by `yarn build`, then `node_modules/.bin/jest`.

DONE
