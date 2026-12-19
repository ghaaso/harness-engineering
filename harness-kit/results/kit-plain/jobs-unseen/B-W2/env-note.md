How to run commands on this machine: this is Windows with no network for installs. This project's tests need Python 3.13
with its packages and a PostgreSQL database; both live in Linux containers. Run any install, build or test command with:

    sh C:/Users/User/Documents/projects/research-runs/kit-plain-unseen/tools/unseen-test.sh B-W2 server . '<command>'

for example '<command>' = 'python -m pytest'. It copies this folder (without .git) into the container, starts a fresh
database beside it, runs your command from the top of the copy, with the network off; nothing is copied back. The packages
the tests need are already installed in the container; no other package can be installed.
