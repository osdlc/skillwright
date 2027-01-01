# Marketplace model

Status: current.

The in-memory object graph a vault loads into: marketplace → plugins → skills, commands, hooks, assets. Harness-neutral and validated. `build` and `check` work from it ([D-COMG](../decisions/D-COMG-marketplace-model-and-translators.md)).

## In code

`Marketplace`, `Plugin` and `Component` in `model/mod.rs`. The wasm export `loadMarketplace` returns a narrow view of it. `skillwright model` and the wasm export `loadModel` give a full one, a `MarketplaceModel`, described in the [model JSON reference](../reference/model-json.md).

## Not to be confused with

The [marketplace](marketplace.md) as a concept, or the built marketplace trees on disk.
