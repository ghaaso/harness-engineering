// pkgs.mjs: where the counting finds the packages that are not built into node (typescript, scip-typescript, scip-python).
// Written for this folder (new file). The folder is the environment variable COUNT_NODE_MODULES, or ./node_modules here.
import path from 'node:path';
export const PKGS = path.resolve(process.env.COUNT_NODE_MODULES || path.join(import.meta.dirname, 'node_modules'));
var DONE
DONE
