# btc-ckb-kit

English | [简体中文](README.zh-CN.md)

Let a CKB contract verify a Bitcoin transaction, and the commitment that transaction makes to a cell.

The contract takes the raw bytes of a Bitcoin transaction and an SPV proof. It computes the txid itself, checks that Bitcoin has buried the transaction deep enough, and then reads the inputs and outputs to make its own decision. Nobody has to vouch that "this transaction happened".

> **Status: proof of concept, testnet only, no code yet.**

## What it does

1. **Verify a Bitcoin transaction.** The submitter provides the transaction bytes with the witness stripped, plus a proof. The contract computes the txid and uses an on-chain SPV client to confirm the block height, the position in the block, and how many blocks sit on top.
2. **Check which cell a Bitcoin transaction commits to.** The Bitcoin transaction carries an `OP_RETURN` output that holds a 4-byte marker and a 32-byte commitment hash. The hash covers a fixed domain tag, a purpose tag, the cell's outpoint and the hash of the CKB block that created the cell; some purposes add a short payload. The contract recomputes the hash from the reference to the committed cell, which is that cell's outpoint and the hash of its creation block. It obtains both itself, either from the input being spent or from a reference recorded on chain when that cell was replaced, and never takes a block hash from the submitter. A block hash cannot be known before the block exists, so a matching commitment shows the cell was already on chain when the Bitcoin transaction was built. Matching is offered as two separate checks, and the application contract chooses: find the output that equals the expected commitment, and require that exactly one output in the transaction carries the marker. Payments use both. The race uses only the first, so other marked outputs may sit in the same transaction.
3. **Check CKB transaction outputs by position.** Who gets paid, how much, and the maximum fee that may be deducted are all checked with the same small set of functions.

## Who needs it

Any application where a CKB contract acts on something that happened on Bitcoin. Two for now:

- `btc-mining-pool-race`: bet on which mining pool mines a given Bitcoin block. The contract settles from the coinbase transaction.
- `btc-ckb-pay` (not started): the buyer pays native BTC on Bitcoin, and the contract hands over an asset on CKB against the payment proof.

The kit carries no business logic. It does not know what a round or an order is.

## Progress

| Milestone | Status |
| --- | --- |
| Parse a Bitcoin transaction, compute the txid, recognise output types | Not started |
| Build and match commitments | Not started |
| Verify an SPV proof inside a contract | Not started |
| Check inside a contract which cell a commitment points to | Not started |
| Basic functions for checking outputs | Not started |
| Off-chain: fetch proofs, build Bitcoin transactions that carry a commitment | Not started |

## Planned layout

Directories appear with the first code that needs them. None exist yet.

```txt
crates/     Rust crates: transaction parsing, SPV checks, commitments, output checks, test fixtures,
            plus off-chain proof fetching and Bitcoin transaction building
vectors/    Test vectors: real Bitcoin transactions, txids and commitments
```

## Dependencies

- [ckb-bitcoin-spv](https://github.com/RGBPlusPlus/ckb-bitcoin-spv): the SPV verifier, at `3f7a0dd` or later. Earlier versions accept proofs built on forged block headers.
- An SPV instance deployed on CKB, and its proof service.

## License

[MIT](LICENSE)
