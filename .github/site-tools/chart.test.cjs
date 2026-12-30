const assert = require("node:assert/strict");
const fs = require("node:fs");
const html = fs.readFileSync("site/index.html", "utf8");
const demo = html.slice(html.indexOf("const COVER ="), html.indexOf("const picture ="));
const chart = new Function(demo + "\nreturn chart;")();
const album = chart("album");

for (const [alias, period] of [["m", "month"], ["monthly", "month"], ["q", "quarter"], ["halfyear", "half"], ["y", "year"], ["all", "alltime"]]) {
  assert.deepEqual(album("2x3 " + alias), album("2x3 " + period));
}
for (const size of ["20x5", "10x10", "1x1"]) assert.ok(album(size).tiles);
for (const invalid of ["21x4", "10x11", "0x3", "0d", "3651d"]) assert.ok(album(invalid).desc);
assert.equal(album("1x1 1d").tiles.length, 1);
assert.equal(album("2x3 3650d").tiles.length, 6);
assert.notEqual(album("month").tiles[0].label, album("week").tiles[0].label);
const artists = chart("artist")("10x10").tiles;
assert.equal(new Set(artists.map(t => t.label)).size, artists.length);
assert.equal(artists.find(t => t.label === "Radiohead").plays, 53);
for (const tile of album("10x10").tiles) assert.ok(fs.existsSync("site/img/covers/" + tile.cover + ".webp"));

for (const [kind, label, plays] of [
  ["artist", "Radiohead", 1204],
  ["album", "Radiohead — OK Computer", 402],
  ["track", "Radiohead — Paranoid Android", 77],
]) {
  const { tiles } = chart(kind)("10x10 alltime");
  assert.equal(tiles.find(t => t.label === label).plays, plays);
  assert.ok(tiles.reduce((sum, t) => sum + t.plays, 0) <= 43500);
}
