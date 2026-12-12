How to run commands on this machine: this is Windows with no network for installs; Python 3.7 and pytest for this project are in a
Linux container. Run any install, build or test command with:

    sh C:/Users/User/Documents/projects/research-runs/kit-plain-pace/tools/linux.sh black-w2-4 . '<command>'

for example '<command>' = 'python tests/test_black.py'. It copies this folder (without node_modules, .venv and .git) into the container and
runs the command there, with the network off; nothing is copied back. The packages this project needs for its tests are installed; no other package can be installed. This folder is on the import path in the container (PYTHONPATH), so black and blackd are imported from it.
