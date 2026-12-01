# btc-ckb-kit

[English](README.md) | 简体中文

让 CKB 合约核实一笔 Bitcoin 交易，以及这笔交易对某个 Cell 的承诺。

合约拿到一笔 Bitcoin 交易的原始字节和 SPV 证明，自己算出 txid，确认它已经被 Bitcoin 收录到足够深，再读它的输入和输出做业务判断。不需要任何人签名担保「这笔交易发生过」。

接入方要知道它依赖两个前提。合约只接受业务 Cell 创建时绑定的那个 SPV 实例给出的证明，验证时不能换实例。设计假设这个实例的运营者持续并如实更新它。实例改为任何人都能更新的公共锁之前，实例的 Client Cell 所记的链上达到深度的交易，合约都当作已确认。

![示意图：一笔带 OP_RETURN 承诺的 Bitcoin 交易和它的 SPV 证明，由 CKB 合约对照 SPV Client Cell 和被承诺的 Cell 核对。](docs/images/overview.zh-CN.svg)

> **状态：PoC，只用于测试网，还没有代码。**

## 它做三件事

1. **核实一笔 Bitcoin 交易。** 提交者给出去掉 witness 的交易字节和证明。合约算出 txid，用链上的 SPV Client 确认它在哪个高度、是块内第几笔、上面还有多少个区块。
2. **核对 Bitcoin 交易承诺了哪个 Cell。** Bitcoin 交易带一个 `OP_RETURN` 输出，里面是 4 字节的标记和一个 32 字节的承诺哈希。这个哈希由固定的域标签、用途标记、Cell 的 outpoint 和生成它的 CKB 区块哈希算出，部分用途另带一小段附加数据。合约按被承诺的那枚 Cell 的引用复算这个哈希，也就是它的 outpoint 和生成它的区块哈希。两者都由合约自己取得：取自正在消费的输入，或者取自这枚 Cell 被替换时记在链上的引用。合约不采用提交者自报的区块哈希。区块哈希在出块前无法预知，所以承诺对得上，就说明这枚 Cell 在那笔 Bitcoin 交易构造之前已经上链。匹配分成两项检查，由业务合约选用：在输出里找到与期望承诺相等的那一个；核对带标记的输出在整笔交易里恰好一个。付款两项都用。赛马只用第一项，同一笔交易里另有带标记的输出也可以。
3. **按位置核对 CKB 交易的输出。** 钱付给谁、付多少、手续费最多扣多少，用同一组基础函数检查。

## 谁会用到

凡是「CKB 合约要根据 Bitcoin 上发生的事来动作」的应用。眼下有两个：

- [`btc-mining-pool-race`](https://github.com/EthanYuan/btc-mining-pool-race)：猜某个 Bitcoin 区块由哪个矿池挖出，合约凭 coinbase 交易判定结果。
- [`btc-ckb-pay`](https://github.com/EthanYuan/btc-ckb-pay)（还没开工）：买家在 Bitcoin 上付原生 BTC，合约凭付款证明把 CKB 上的资产交给买家。

工具箱不带业务。它不知道什么是一局比赛，什么是一张订单。

## 设计稿

共用设计见 [docs/design.zh-CN.md](docs/design.zh-CN.md)：网络与 SPV 实例、怎样用 SPV 核实一笔 Bitcoin 交易、承诺格式和实现约定。目前只有中文稿，英文版等规则稳定以后再出。

## 进度

| 里程碑 | 状态 |
| --- | --- |
| 解析 Bitcoin 交易，算 txid，认出输出类型 | 未开始 |
| 承诺的生成与匹配 | 未开始 |
| 在合约里验证 SPV 证明 | 未开始 |
| 在合约里核对承诺指向的 Cell | 未开始 |
| 输出核对的基础函数 | 未开始 |
| 链下：取证明，构造带承诺的 Bitcoin 交易 | 未开始 |

## 计划中的目录

目录随第一份代码出现，现在还没有。

```txt
crates/     Rust crate：交易解析、SPV 核对、承诺、输出核对、测试夹具，以及链下的取证和 Bitcoin 交易构造
vectors/    测试样本：真实的 Bitcoin 交易、txid 和承诺
```

## 依赖

- [ckb-bitcoin-spv](https://github.com/RGBPlusPlus/ckb-bitcoin-spv)：SPV 验证库，版本不低于 `3f7a0dd`。更早的版本会放过建立在伪造区块头上的证明。
- CKB 上已部署的 SPV 实例，和它的取证服务。

## 许可证

[MIT](LICENSE)
