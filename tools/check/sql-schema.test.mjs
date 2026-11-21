import assert from "node:assert/strict";
import { test } from "node:test";

import { mkdirSync, mkdtempSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { checkCrate, crates, statements, stringLiterals } from "./sql-schema.mjs";

test("literals are read as Rust reads them, outside comments and test modules", () => {
  const source = [
    'let a = "SELECT x \\',
    '         FROM t";',
    "// let b = \"SELECT nope FROM gone\";",
    "let c = '\"';",
    'let d = r#"DELETE FROM t WHERE x = "y""#;',
    "#[cfg(test)]",
    "mod tests {",
    '    fn f() { let e = "SELECT * FROM only_in_tests"; }',
    "}",
    'let g = "UPDATE t SET x = 1";',
  ].join("\n");
  assert.deepEqual(
    stringLiterals(source).map(({ text, line }) => [text, line]),
    [
      ["SELECT x FROM t", 1],
      ['DELETE FROM t WHERE x = "y"', 5],
      ["UPDATE t SET x = 1", 10],
    ],
  );
});

test("a format! template is counted, not checked, and plain words are not SQL", () => {
  const source = 'format!("SELECT {} FROM t", c); let s = "Select a file"; let u = "UPDATE t SET x = ?1";';
  const { checked, templates } = statements(source);
  assert.equal(templates, 1);
  assert.deepEqual(
    checked.map((s) => s.sql),
    ["UPDATE t SET x = ?1"],
  );
});

function crate(rust) {
  const root = mkdtempSync(join(tmpdir(), "sql-schema-"));
  const dir = join(root, "crates", "demo");
  mkdirSync(join(dir, "migrations"), { recursive: true });
  mkdirSync(join(dir, "src"), { recursive: true });
  writeFileSync(join(dir, "migrations", "0001-schema.sql"), "CREATE TABLE item (id INTEGER PRIMARY KEY, name TEXT NOT NULL) STRICT;");
  writeFileSync(join(dir, "src", "lib.rs"), rust);
  return { root, dir };
}

test("each crate with migrations and src is found", () => {
  const { root, dir } = crate("");
  assert.deepEqual(crates(root), [dir]);
});

test("a statement the schema takes passes, a batch included", () => {
  const { root, dir } = crate(
    'db.execute("INSERT INTO item (name) VALUES (?1)", p)?; db.execute_batch("DELETE FROM item; INSERT INTO item (name) VALUES (\'a\');")?;',
  );
  const result = checkCrate(root, dir);
  assert.equal(result.checked, 2);
  assert.deepEqual(result.failures, []);
});

test("a column the schema no longer has fails, with its file and line", () => {
  const { root, dir } = crate('\n\ndb.query_row("SELECT label FROM item WHERE id = ?1", p, f)?;');
  const { failures } = checkCrate(root, dir);
  assert.equal(failures.length, 1);
  assert.equal(failures[0].file, "crates/demo/src/lib.rs");
  assert.equal(failures[0].line, 3);
  assert.match(failures[0].error, /no such column: label/);
});
