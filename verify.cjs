// Offline recovery and self-check for the supplied DesktopCat 0.5.0 x64 build.
const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const { createHash } = require('node:crypto')
const { brotliDecompressSync } = require('node:zlib')
const sha = data => createHash('sha256').update(data).digest('hex')
const exe = fs.readFileSync(path.join(__dirname, 'evidence/package/desk_pet.exe'))
assert.equal(sha(exe), '3bc57339d39d5ec73ebf20b2985959a5ee6def15fb4f5fc72f7d119b76de59b3')
if (process.argv[2]) assert.equal(sha(fs.readFileSync(process.argv[2])),
  'bd6aff217c699e6330fcdfcb847aa5896cf6f54d05373f9b0126d93c81b519d3')

// Each Tauri entry is two Rust slices. Convert .rdata VAs to raw file offsets.
const out = path.join(__dirname, 'recovered')
const rows = ['resource,file_offset,stored_bytes,decoded_bytes,sha256']
const scripts = []
for (let i = 0x1ee8f60; i < 0x1ee9080; i += 32) {
  const [key, len, start, size] = [0, 8, 16, 24].map(n =>
    Number(exe.readBigUInt64LE(i + n)) - (n % 16 ? 0 : 0x140aa3000 - 0xaa1a00))
  const name = exe.toString('utf8', key, key + len)
  assert.match(name, /^\/(?:[\w-]+\/)*[\w-]+\.\w+$/)
  assert.equal(start, key + len)
  const data = brotliDecompressSync(exe.subarray(start, start + size), { maxOutputLength: 32 << 20 })
  const file = path.join(out, name)
  if (!fs.existsSync(file)) {
    fs.mkdirSync(path.dirname(file), { recursive: true })
    fs.writeFileSync(file, data, { flag: 'wx' })
  }
  assert.equal(sha(fs.readFileSync(file)), sha(data), name)
  if (name.endsWith('.js')) {
    const hash = createHash('sha256').update(data).digest('base64')
    assert.ok(exe.includes("'sha256-" + hash + "'"), name)
    scripts.push(name)
  }
  rows.push([name, '0x' + start.toString(16), size, data.length, sha(data)].join(','))
}
assert.equal(scripts.length, 4)
const runtime = path.join(out, 'pets/cat-demo/runtime')
const pet = JSON.parse(fs.readFileSync(path.join(runtime, 'pet.json')))
const {frames} = JSON.parse(fs.readFileSync(path.join(runtime, 'atlas.json')))
const png = fs.readFileSync(path.join(runtime, 'atlas.png'))
const width = png.readUInt32BE(16), height = png.readUInt32BE(20)
for (const { frame: {x,y,w,h} } of Object.values(frames))
  assert.ok(x >= 0 && y >= 0 && w > 0 && h > 0 && x+w <= width && y+h <= height)
const used = new Set(Object.values(pet.states).flatMap(state => state.frames))
assert.deepEqual(used, new Set(Object.keys(frames)))
const csv = rows.join('\n') + '\n'
const inventory = path.join(__dirname, 'evidence/assets.csv')
if (!fs.existsSync(inventory)) fs.writeFileSync(inventory, csv, {flag:'wx'})
assert.equal(fs.readFileSync(inventory, 'utf8'), csv)
console.log('Verified 9 resources, 4 embedded script hashes,', Object.keys(pet.states).length,
  'states,', used.size, 'frames,', width + 'x' + height, 'atlas.')
