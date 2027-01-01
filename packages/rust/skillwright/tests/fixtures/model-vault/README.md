# model-vault

The vault whose `skillwright model` output is pinned in
`../golden/model-vault.json`. The CLI's test and `@osdlc/tradecraft-wasm`'s
both compare with that file, which is what shows they give one document.

It holds one of everything the document can say: each segment type, each link
form, a command, an agent, harness blocks, arguments, a shared file, and a
plugin whose note states nothing.
