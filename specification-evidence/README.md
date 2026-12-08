# Shared RDF requirement evidence

The target is implementation across the shared RDF crates. This evidence is separate from the structural crate's own coverage percentage.

The audited Concepts inventory currently has 207 entries, including conditional datatype contracts, informative guidance and contextual conformance definitions. The inventory is still subject to audit; its size is not a W3C score or an exhaustive count of every transitive specification clause.

The executed baseline verifies **168 of 200 implementable contracts (84.0%)**, with all **207 inventory entries** visible: 66 structural requirements, three JSON/XML interpretation requirements and 78 conditional datatype-mapping requirements covering all 39 compatible XSD types in both revisions in rdf-reasoning, four IRI-resolution/conversion requirements in iri-rfc3987, and seventeen graph/catalog inspection and graph/dataset isomorphism requirements in inference-engine. The 32 unverified implementable contracts remain in the denominator: 28 recorded gaps and four contextual algorithm contracts. Five guidance items and two umbrella declarations are tracked separately, with per-ID category rationales in the inventory; they are not implemented-code claims. Optional, ambiguous and blocked algorithms remain implementable contracts. A gap means passing evidence is not yet recorded; it does not establish that no implementation exists anywhere. An algorithm labelled context remains unimplemented in this metric; that status never excludes it from the denominator. A documented freshness precondition is not a global-freshness algorithm. The two absolute-IRI admission entries include the fixed dependency adopted in model 0.7.11, alongside checked term and transport controls and compile-fail regressions for invalid defaults.

`shared-requirements.json` names immutable execution-input revisions, exact Rust unit-test names, source files and dated specification URLs. `shared-results.json` records the actual successful executions at those inputs. It reports reviewed-inventory implementation coverage, not exhaustive W3C certification or semantic completeness from finite tests. Refusal-only or stub tests cannot satisfy a positive algorithm contract. Twelve proposed missing denotation/fragment-meaning rows remain under separate audit and are not silently added to this reviewed denominator.

The runner is introduced in [PR 105](https://github.com/legra-ai/rdf-structural-model/pull/105). The semantic test markers are introduced in [rdf-reasoning PR 125](https://github.com/legra-ai/rdf-reasoning/pull/125); those commits are evidence inputs, not claims of publication. The eight dateTime, dateTimeStamp, date and time rows use the exact merged source from [rdf-reasoning PR 131](https://github.com/legra-ai/rdf-reasoning/pull/131); the remaining sixteen duration and partial-calendar rows use one coherent merged source including [PR 132](https://github.com/legra-ai/rdf-reasoning/pull/132), [PR 133](https://github.com/legra-ai/rdf-reasoning/pull/133) and the checked IRI cohort alignment in [PR 134](https://github.com/legra-ai/rdf-reasoning/pull/134). These are bounded lexical-to-value mappings and local identity contracts, not timeline ordering, canonical serialization or full XSD conformance. IRI resolution test markers are introduced in [iri-rfc3987 PR 88](https://github.com/legra-ai/iri-rfc3987/pull/88), and explicit conversion in [PR 89](https://github.com/legra-ai/iri-rfc3987/pull/89). The runner rejects omitted catalog entries, altered execution inputs, missing markers, nonexistent tests, ignored tests and zero-match executions. Execution-input checks conservatively include every root-level Rust file, including ignored/untracked files, alongside the existing source/test trees, Cargo manifests/locks and configuration; the same checks run before and after tests. The runner does not infer a Rust module graph.

After checking out the declared execution inputs, reproduce with:

```console
python3 scripts/test-shared-requirements.py \
  --catalog tests/fixtures/concepts-requirements.json \
  --manifest specification-evidence/shared-requirements.json \
  --owner rdf-structural-model=/absolute/model-checkout \
  --owner rdf-reasoning=/absolute/reasoning-checkout \
  --owner iri-rfc3987=/absolute/iri-checkout \
  --owner inference-engine=/absolute/engine-checkout \
  --output shared-results.json
```

Source, test, manifest, lockfile and build inputs must match their declared revisions before and after execution. Repository documentation may advance independently. No runtime RDF validator is introduced.

The explicit `Rdf11Literal` family accepts facet-free datatype IRIs under RDF 1.1; RDF 1.2 `Literal` retains its directional-facet restrictions. The positive family test closes the historical reserved-datatype representation boundary without changing either standard’s contract.

The engine evidence uses the exact merged [PR 162](https://github.com/legra-ai/inference-engine/pull/162) source, including root Rust build helpers. It covers asserted graph nodes, recursive term occurrence, graph groundness and default-graph selection through immutable caller-owned snapshots. Provider identity, admission and snapshot obligations remain explicit. Supplementary engine empty-catalog tests do not add entries: the two empty-graph declaration requirements retain their existing model owner/tests. This is source evidence, separate from alpha registry publication verification.

The eleven isomorphism entries use the actual published `inference-engine 0.1.0-alpha.31` source at `d24636452140846544d4afb0014ef5fef0739ef4`, including the merged [isomorphism finder PR 166](https://github.com/legra-ai/inference-engine/pull/166). Eight executable requirement tests include successful and failing bijections, fixed-term identity, duplicate-insensitive two-way membership, recursive triple terms and one global mapping across default/named/empty graphs. All earlier graph-inspection evidence was replayed at this same coherent engine revision. Caller-supplied identity bridges, admitted immutable snapshots and scratch-storage contracts remain prerequisites; these tests do not establish graph-set admission or dataset graph-name uniqueness. Both corresponding enforcement rows remain gaps. The pinned source evidence is distinct from registry artifact verification.
