# Embedding and reranker feasibility

Status: the embedding architecture has a matching Rust crate candidate, but
exact numeric parity is unproved. The default local reranker is a different
model from the Rust `fastembed` crate's listed reranker models; reproducing it
requires a separate ONNX/tokenizer spike or a user-approved model change.

## Current effective behavior

- `src/providers/embed-provider.ts` selects a configured remote provider when
  `embeddingApiBase` is set; otherwise it lazily constructs the local provider.
  The local `FastembedEmbedProvider` uses `BGE-small-en-v1.5` /
  `EmbeddingModel.BGESmallENV15`, dimension 384, caps input by the configured
  character limit (default 8,000), and stores its model under the data directory.
  See `src/providers/embed-provider.ts:42`,
  `src/embedding/fastembed-provider.ts:72-103, 155-205`, and
  `src/config.ts:755-757`.
- `src/config.ts:705-719` defaults the reranker backend to `onnx`, but the
  local `TransformersRerankProvider` hardcodes
  `Xenova/ms-marco-MiniLM-L-6-v2`; it tokenizes query/document pairs, reads
  raw single-label logits, sorts descending and applies `topK`. Its configured
  max length defaults to 512. The separate `rerankerModel` config default is
  `bge-reranker-v2-m3`, but the local ONNX provider does not read that field;
  config alone therefore does not identify the model actually executed.
  See `src/providers/rerank-provider.ts:100-140`,
  `src/search/reranker/transformers-rerank-provider.ts:56-62, 76-128`, and
  `src/config.ts:716-719`.
- Remote embedding and reranking modes remain configurable alternatives. They
  must not be conflated with the default local inference path.

## Rust candidate evidence

The [fastembed 7.8.0 crate metadata](https://crates.io/api/v1/crates/fastembed/7.8.0)
reports Apache-2.0, edition 2021 and MSRV 1.88. Its model enum includes
[`BGESmallENV15`](https://docs.rs/fastembed/7.8.0/fastembed/enum.EmbeddingModel.html)
for `BAAI/bge-small-en-v1.5`; its public API documents `TextEmbedding` and
vector output. That is a plausible embedding engine, not proof that its
tokenizer, preprocessing, normalization, model artifact and vector values match
the current Node binding.

The same version's
[`RerankerModel` enum](https://docs.rs/fastembed/7.8.0/fastembed/enum.RerankerModel.html)
lists BGE and Jina models, not `Xenova/ms-marco-MiniLM-L-6-v2`. Its high-level
`TextRerank` API may therefore not preserve the current default reranker.
`ort` plus tokenizers and the exact ONNX/tokenizer artifacts remains a possible
path, but no working Rust spike or artifact identity check has established it.

## Required tests and consequence

For embedding, establish original-vs-Rust outputs for empty, long and Unicode
inputs, batching, configured truncation, dimensions and persisted vectors. Pin
the precise model files and tokenizer assets; compare raw vectors exactly
first, with no tolerance.

For reranking, verify artifact revision and tokenizer, query/document pair
encoding, special tokens, padding/truncation, logits shape and raw score,
top-K behavior, stable tie ordering, errors, lazy load, cache recovery and
dispose. Also test the configured remote path separately.

Do not substitute BGE/Jina or introduce numeric tolerances to obtain a pass.
Model download, artifact identity and inference output remain feasibility
blockers for dependent search units.
