# Image of <job id>

The job's own runtime and the packages of the end commit installed, no source. The network is on for the build of the
image only; runs use it with the network off. Pin the base image by digest (`FROM name@sha256:...`) so the image is the
same on every build.

The recipe (the fenced block marked dockerfile):

```dockerfile
FROM <runtime image>@sha256:<digest>
WORKDIR /work
COPY <the install's files> ./
RUN <install command> \
 && rm -f <only the install's own files>
```

The files of the end commit the install needs (one path a line; `*` is a pattern for a name, `**` for any depth):

```context-files
package.json
yarn.lock
```

The installed packages must stay in `/work` (`/work/node_modules`, or `/work/.venv`): each command of a run links them
into the copy of the run folder. Do not delete anything under `node_modules/.bin` or any link the test runner needs.

DONE
