// Every SQL statement in the Rust code, prepared against its crate's schema
// (FREE-SQL, D-APP-088). A crate with a `migrations/` folder of `.sql` files
// beside its `src/` has its migrations run, in name order, into an empty
// in-memory SQLite, and each SQL string literal in `src/` is prepared there,
// so a table or column the schema no longer has fails here, even in code no
// test runs. Literals in a `#[cfg(test)]` module are left out, since tests make
// their own tables. A literal with `{` is a `format!` template and is counted,
// not checked, unless each `{NAME}` in it is a string constant of the same
// file: then it is filled and prepared like the rest. A `{name}` that is not
// one is a warning until Uplink's stores land in 38v, then a failure (FREE-SQL). It reads the repo's shape, not any one feature.

import { readdirSync, readFileSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { DatabaseSync } from "node:sqlite";

/** A string starts a statement when it begins with one of these, in capitals. */
const STATEMENT = /^\s*(SELECT|INSERT|UPDATE|DELETE|WITH|REPLACE|CREATE|ALTER|DROP)\s/;

/**
 * Each string literal in Rust source outside test modules, with the line it
 * starts on and its offset: { text, line, at }. Comments, char literals, and raw strings are
 * read as Rust does; `\` at a line end drops the newline and the indent after.
 */
export function stringLiterals(source) {
  const found = [];
  let i = 0;
  let line = 1;
  let depth = 0;
  let testFrom = null; // brace depth a #[cfg(test)] module opened at
  let testPending = false;
  const at = (s) => source.startsWith(s, i);
  const step = () => {
    if (source[i] === "\n") line += 1;
    i += 1;
  };
  while (i < source.length) {
    if (at("//")) {
      while (i < source.length && source[i] !== "\n") step();
    } else if (at("/*")) {
      while (i < source.length && !at("*/")) step();
      step();
      step();
    } else if (at("#[cfg(test)]")) {
      testPending = true;
      i += "#[cfg(test)]".length;
    } else if (/^r#*"/.test(source.slice(i, i + 8)) && !/\w/.test(source[i - 1] ?? "")) {
      const hashes = source.slice(i + 1).match(/^#*/)[0];
      const start = line;
      const startAt = i;
      i += 2 + hashes.length;
      const close = `"${hashes}`;
      let text = "";
      while (i < source.length && !at(close)) {
        text += source[i];
        step();
      }
      i += close.length;
      if (testFrom === null) found.push({ text, line: start, at: startAt });
    } else if (source[i] === '"') {
      const start = line;
      const startAt = i;
      step();
      let text = "";
      while (i < source.length && source[i] !== '"') {
        if (source[i] === "\\") {
          const next = source[i + 1];
          if (next === "\n") {
            step();
            step();
            while (/\s/.test(source[i])) step();
            continue;
          }
          text += { n: "\n", t: "\t", r: "\r", 0: "\0" }[next] ?? next;
          step();
          step();
        } else {
          text += source[i];
          step();
        }
      }
      step();
      if (testFrom === null) found.push({ text, line: start, at: startAt });
    } else if (/^'(\\.|[^\\'])'/.test(source.slice(i, i + 4)) || /^'\\u\{/.test(source.slice(i, i + 4))) {
      const end = source.indexOf("'", i + 2);
      while (i <= end) step();
    } else if (source[i] === "{") {
      if (testPending) {
        testFrom = testFrom ?? depth;
        testPending = false;
      }
      depth += 1;
      step();
    } else if (source[i] === "}") {
      depth -= 1;
      if (testFrom !== null && depth === testFrom) testFrom = null;
      step();
    } else if (source[i] === ";" && testPending) {
      testPending = false; // a #[cfg(test)] item with no body, such as a `use`
      step();
    } else {
      step();
    }
  }
  return found;
}

/** The file's string constants, `const NAME: &str = "...";`, by name. */
export function constants(source, literals = stringLiterals(source)) {
  const found = new Map();
  for (const match of source.matchAll(/\bconst\s+([A-Z][A-Z0-9_]*)\s*:\s*&(?:'static\s+)?str\s*=\s*/g)) {
    const end = match.index + match[0].length;
    const literal = literals.find((each) => each.at === end || (each.at > end && !source.slice(end, each.at).trim()));
    if (literal) found.set(match[1], literal.text);
  }
  return found;
}

/**
 * The statements among a file's literals: { sql, line } to check, how many
 * are templates left unchecked, and { line, error } for a `{name}` that is
 * not a constant of the file.
 */
export function statements(source) {
  const literals = stringLiterals(source);
  const known = constants(source, literals);
  const checked = [];
  const unknown = [];
  let templates = 0;
  for (const { text, line } of literals) {
    const missing = [];
    const filled = text.replace(/\{([A-Za-z_][A-Za-z0-9_]*)\}/g, (whole, name) => {
      if (known.has(name)) return known.get(name);
      missing.push(name);
      return whole;
    });
    if (!STATEMENT.test(filled)) continue;
    if (missing.length) unknown.push({ line, error: `{${missing.join("}, {")}} is not a string constant of this file (FREE-SQL)` });
    else if (filled.includes("{")) templates += 1;
    else checked.push({ sql: filled, line });
  }
  return { checked, templates, unknown };
}

/** Prepare one statement; a batch runs inside a savepoint that is rolled back. Returns the error, or null. */
export function prepareError(db, sql) {
  const body = sql.trim().replace(/;\s*$/, "");
  try {
    if (body.includes(";")) {
      db.exec("SAVEPOINT sql_schema_check");
      try {
        db.exec(body);
      } finally {
        db.exec("ROLLBACK TO sql_schema_check; RELEASE sql_schema_check");
      }
    } else {
      db.prepare(body);
    }
    return null;
  } catch (error) {
    return error.message;
  }
}

/** A database with the crate's migrations run, in file-name order. */
export function migrated(migrationsDir) {
  const db = new DatabaseSync(":memory:");
  for (const file of readdirSync(migrationsDir).filter((f) => f.endsWith(".sql")).sort()) {
    db.exec(readFileSync(join(migrationsDir, file), "utf8"));
  }
  return db;
}

function rustFiles(dir) {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return rustFiles(path);
    return entry.name.endsWith(".rs") ? [path] : [];
  });
}

/** Each crate folder under the root with both `migrations/` and `src/`. */
export function crates(root) {
  const isDir = (path) => {
    try {
      return statSync(path).isDirectory();
    } catch {
      return false;
    }
  };
  const found = [];
  const walk = (dir, level) => {
    if (level > 4) return;
    if (isDir(join(dir, "migrations")) && isDir(join(dir, "src"))) found.push(dir);
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
      if (!entry.isDirectory() || entry.name.startsWith(".") || ["node_modules", "target"].includes(entry.name)) {
        continue;
      }
      walk(join(dir, entry.name), level + 1);
    }
  };
  walk(root, 0);
  return found.sort();
}

/** Check one crate: { checked, templates, failures and warnings: [{ file, line, error }] }. */
export function checkCrate(root, crate) {
  const db = migrated(join(crate, "migrations"));
  const result = { checked: 0, templates: 0, failures: [], warnings: [] };
  for (const file of rustFiles(join(crate, "src"))) {
    const { checked, templates, unknown } = statements(readFileSync(file, "utf8"));
    result.templates += templates;
    for (const { line, error } of unknown) result.warnings.push({ file: relative(root, file), line, error });
    for (const { sql, line } of checked) {
      result.checked += 1;
      const error = prepareError(db, sql);
      if (error) result.failures.push({ file: relative(root, file), line, error });
    }
  }
  db.close();
  return result;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const root = process.cwd();
  let failed = 0;
  for (const crate of crates(root)) {
    const { checked, templates, failures, warnings } = checkCrate(root, crate);
    const name = relative(root, crate);
    console.log(`${failures.length ? "FAIL" : "ok  "} ${name}: ${checked} statements prepared, ${templates} format! templates not checked`);
    for (const { file, line, error } of failures) console.log(`     ${file}:${line}: ${error}`);
    for (const { file, line, error } of warnings) console.log(`WARN ${file}:${line}: ${error}`);
    failed += failures.length;
  }
  process.exit(failed ? 1 : 0);
}
