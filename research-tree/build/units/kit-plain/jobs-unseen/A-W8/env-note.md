How to run commands on this machine: this is Windows with no network for installs. The server's tests need Python and a
PostgreSQL database; the web part's tests need Node 22 with this project's packages. Both live in Linux containers. Run
any install, build or test command with:

    sh C:/Users/User/Documents/projects/research-runs/kit-plain-unseen/tools/unseen-test.sh A-W8 server . '<command>'
    sh C:/Users/User/Documents/projects/research-runs/kit-plain-unseen/tools/unseen-test.sh A-W8 web . '<command>'

For example '<command>' = 'cd backend && pytest -rs' with the part "server", and 'npm test' with the part "web". It copies
this folder (without .git, node_modules and __pycache__) into the container, starts a fresh database for the server part and
applies the migrations (alembic upgrade head in backend/) before your command, runs your command from the top of the copy,
with the network off; nothing is copied back. The packages the tests need are already installed in the containers; no other
package can be installed.
