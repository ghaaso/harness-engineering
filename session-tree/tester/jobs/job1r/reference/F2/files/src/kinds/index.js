// imports (one line for each reader)
export const readers = {
  // entries (one line for each reader)
};

export function readKind(name, text) {
  if (!Object.hasOwn(readers, name)) throw new RangeError(`unknown kind ${name}`);
  return readers[name](text);
}

export function kindNames() {
  return Object.keys(readers).sort();
}
