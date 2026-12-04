# Bitcoin 交易对 CKB Cell 的承诺协议

[English](cell-commitment.md) | 简体中文

> 协议草案 v0｜2026-12-04

卖家锁住 17 号 Spore，约定由甲付 20 万聪。甲付款时才选定自己的冷钱包。卖家和验货的合约都需要知道两件事：这笔 BTC 付的是哪张订单，甲签准把作品交给谁。第一个问题靠 Bitcoin 输出对订单 Cell 的承诺，第二个问题还要验证甲对这笔交易的签名。

**现有三个用途足以表达封盘、固定收件人付款和付款时指定收件人。** 给服务 X 一笔可撤销、可分次使用的额度，需要另外定义授权指令和 CKB 状态转换。第 2 节用一笔付款说明买家能签准什么，第 3 节用一笔代扣说明还缺哪些规则。

## 1. 一笔 Bitcoin 输出承诺哪些字节

```text
commit = ckbhash(domain ‖ purpose ‖ out_point ‖ block_hash ‖ payload)
scriptPubKey = 6a 24 43 4b 42 50 ‖ commit[32]
```

`6a` 是 `OP_RETURN`，`24` 直接压入 36 字节，`43 4b 42 50` 是 ASCII `CKBP`。整个脚本恰好 38 字节。既有设计只规定四字节标记，其中的 `P` 没有单独定义，用途由 `purpose` 指定。用途、版本和收件地址都无法从 Bitcoin 输出直接读出。钱包和合约按业务 Cell 约定的版本与用途，用同样的字节复算。

| 字段 | 编码和取值 |
| --- | --- |
| `domain` | **候选 v0** 用 ASCII `ckb-btc/commit/v0`。已有设计和工具箱样例用 `ckb-btc-poc/commit/v1`。逐字节拼接，无引号、长度前缀、分隔符或结尾零。 |
| `purpose` | 恰好 1 字节。只接受当前业务分支指定的用途。 |
| `out_point` | CKB Cell 的交易哈希原始 32 字节，后接输出序号 `u32LE`，共 36 字节。CKB 哈希按其序列化顺序取值。 |
| `block_hash` | 生成这枚 Cell 的 CKB 区块头哈希，原始 32 字节。 |
| `payload` | 严格按下表拼接。`pay_vout` 是从 0 开始的**卖家收款输出序号**。`recipient_lock_hash` 是完整 Molecule `Script` 的 CKB 哈希，包含 `code_hash`、`hash_type` 和 `args`。 |

`ckbhash` 使用 BLAKE2b，输出长度参数为 32，personalization 为 16 字节 ASCII `ckb-default-hash`，无密钥。所有哈希都对二进制原文计算。[CKB 哈希实现](https://docs.rs/ckb-hash/1.0.1/src/ckb_hash/lib.rs.html) · [CKB 交易和 Script 结构](https://github.com/nervosnetwork/rfcs/blob/master/rfcs/0022-transaction-structure/0022-transaction-structure.md)

| 用途 | `payload` | 业务合约接受什么 |
| --- | --- | --- |
| `0x01`　赛马封盘 | 空，0 字节 | 存在一个逐字节匹配原封盘 Cell 的输出即可。允许同一交易承诺别局。只读封盘方案无需这笔交易。 |
| `0x02`　固定收件人付款 | `pay_vout:u32LE`，4 字节 | 匹配本订单，整笔交易恰有一个带标记输出。收件 lock 已在订单内。 |
| `0x03`　付款时指定收件人 | `pay_vout:u32LE ‖ recipient_lock_hash[32]`，36 字节 | 与固定收件人付款同样核对唯一性，另验登记付款人的签名和实际交货输出。 |

**两种检查要分开实现。** 匹配要比较全部 38 字节。付款还要遍历所有输出，数出以 `6a24434b4250` 开头的脚本，包括有此前缀但长度错误的脚本。计数须为 1。这让一笔付款只能结一张订单。封盘允许多个匹配项，因为每局只需证明自己的封盘记录及时上了 Bitcoin。

合约从正在消费的输入取得 outpoint，按输入读取生成区块头并复算哈希，该头须列入 `header_deps`。封盘后若 Round 已因赔付或申请退款而改写，则取首次改写时从原封盘 Cell 核验并写入、随后原样传递的 `seal_ref`。若同一 Cell 创建交易在 CKB 重组后进了另一个块，原承诺失配。现行客户端在封盘承诺或付款前等 24 个 CKB 确认。Bitcoin 收录、高度和深度由绑定的 SPV 实例另验。[CKB Header Deps](https://github.com/nervosnetwork/rfcs/blob/master/rfcs/0022-transaction-structure/0022-transaction-structure.md#header-deps)

## 2. 甲怎样签准 17 号作品的收件人

1. **卖家开单。** 订单锁住 17 号，写定卖家收款脚本、20 万聪净价、付款截止高度、最低确认深度和 SPV 实例。选择 `mode = 1`，登记甲的非零 `payer_pkh`，收件 lock 留空。甲在 Bitcoin 上可选登记公钥控制的另一个原生 P2WPKH UTXO 付款。
2. **甲检查并签名。** 钱包向甲展示作品、卖家收款额和冷钱包，将冷钱包完整 `Script` 序列化。离线样例中，甲花 205,000 聪，输出 0 找零 4,500 聪，输出 1 给卖家 200,000 聪，输出 2 携带 `0x03` 承诺，矿工费 500 聪。钱包在广播前保存完整收件 Script，让接手续办的人也能取得原文。
3. **CKB 合约验付款和签名。** 任何人都可提交去掉 witness 的付款交易、SPV 证明、前序交易、`auth_vin`、`pay_vout` 和买家的授权材料（完整收件 Script、33 字节压缩公钥、DER 签名及类型字节）。合约按下表验证。
4. **合约交货。** 若订单是 CKB 输入 `i`，作品必须出现在输出 `i`，lock 等于甲签准的完整 Script。有效的第三方能代交，无法改收件人。

| 合约核对什么 | 省掉这一步会怎样 |
| --- | --- |
| 对付款原文算 txid，用订单固定的 SPV 实例证明收录，高度不晚于截止且达到约定深度。`pay_vout` 处脚本等于卖家收款脚本，金额不低于净价。 | 单有承诺或签名，卖家可能没有按时收到足额 BTC。 |
| `auth_vin` 引用的 txid 与去 witness 前序交易的 txid 一致，按前序输出序号取金额和脚本。脚本必须是 `0014 ‖ payer_pkh`，公钥 HASH160 必须等于 `payer_pkh`。 | 其他付款人可能取得选收件人的权利，或提交者可替换验签使用的前序金额。 |
| 精确匹配唯一 `CKBP` 标记，按订单输入、生成区块、`pay_vout` 及完整收件 Script 的哈希复算 `0x03`。签名末字节严格等于 `01`。用真实前序金额、序列化 scriptCode `1976a914 ‖ payer_pkh ‖ 88ac` 按 BIP143 为该输入重算 `SIGHASH_ALL` 并验 secp256k1 ECDSA。 | 只证明甲花过某个输入，不能证明甲签准了这笔卖家付款和这个收件人。该签名覆盖全部输出，包含承诺。 |
| 订单脚本组恰有一个输入，其他输入不带 type。输出 `i` 的 lock 与许可一致，type 和 data 与订单输入相同，容量至少保留输入容量减去订单约定的 `max_fee` 与合约硬上限中较小的金额。 | 即使 Bitcoin 付款正确，作品仍可能被改投、替换或扣去过多容量。 |

SPV 证明的是去 witness 交易的 txid。合约独立验证提交的签名对这笔已收录交易有效，无需证明它就是区块内那份 witness。本用途的授权输入限原生 P2WPKH。改用 P2TR 或 P2SH 作为授权输入需要另订验签规则。[BIP141](https://bips.dev/141/) · [BIP143](https://bips.dev/143/)

**出了问题，钱和作品分别归谁？** 甲付两次并指定不同收件人，两笔 BTC 都进卖家钱包，先在 CKB 消费订单的有效交货只转出一次作品。若只留存哈希、无人能提供完整收件 Script，或证明迟到让卖家按订单条款先取回作品，卖家可能同时拿到货款和作品。签准收件人解决的是交给谁，BTC 退款仍须另行处理。

## 3. 同一套字节能否授权服务代扣 10 枚

甲有 100 枚 T，要让服务 X 累计最多付出 10 枚，并能随时撤销。甲设额度时还不知道第一笔付给谁。`0x03` 只能给一张既有卖单选定一个收件 lock；它没有表达资产余额、谁能代扣、余下额度和撤销条件。直接转移任意 CKB 资产也需要自己的指令定义。

| 动作 | CKB 上必须能验证的结果 |
| --- | --- |
| 甲用 Bitcoin 签准额度 10 | 核验甲的身份和被授权资产，按指令创建由指定 X 行使代扣权的 Cell。余额 100、可用额度 10，甲保留撤销权。 |
| X 用自己的 CKB 签名给商家付 3 | 商家实收 3。唯一后继 Cell 保留原条款，余额 97、额度 7。此时要求付 8 须被拒绝。普通额度允许 X 在上限内选择收款人，包括 X 自己。 |
| 甲撤销剩余授权 | 甲签准消费当前委托 Cell，97 枚回到仅由甲控制的 lock。撤销与下一笔代扣争用同一输入，CKB 先确认的一笔生效。 |

这类代扣授权可以继续在 Bitcoin 只放 32 字节摘要。扩展要先给**新用途**定义可独立序列化的指令，固定网络与验证脚本的适用范围、操作、授权资产输入，以及允许的输出、找零和费用。要逐笔限制商家和金额，还要有可核验的账单、序号及唯一后继。合约须执行设额、扣款和撤销的状态转换，钱包须在签名前展示对应权利。上表给出可验收的最小流程；本草案保留三个既有用途的含义。

## 4. 与 RGB++ 哪一层可以共用

持有人想用 BTC 输入 B 操作资产时，普通 `RGBPP_lock` 若绑定 UTXO A，转移时仍须花 A。本协议的订单已受 CKB 业务 lock 约束，甲可用自己登记公钥下的 B 签准收件人。已经由 `RGBPP_lock` 控制的资产要先满足原锁条件，例如经 Leap 把资产交给 CKB 业务合约，再按该合约授权。[RGB++ 绑定与 Leap 设计](https://github.com/utxostack/RGBPlusPlus-design/blob/main/docs/lockscript-design-prd-en.md)

| 比较项 | RGB++ 标准转移 | 本协议 |
| --- | --- | --- |
| Bitcoin 的输出 | 参考合约只取第一个 `OP_RETURN`，要求全长 34 字节，即 `6a20 ‖ digest[32]`。 | `6a24 ‖ "CKBP" ‖ commit[32]`，全长 38 字节。付款统计带 `CKBP` 标记的输出。 |
| 摘要约束谁 | SHA256d 覆盖 `RGB++` 域、版本、输入输出数量、所选前缀的 CKB 输入 outpoint 和按规则归一化的输出及 data。原锁另验绑定 UTXO 的花费。 | CKB 哈希覆盖用途、指定 Cell 及其生成区块、该用途的参数。订单另验登记身份和实际交货输出。 |

两个验证器不能互认对方的单个输出。RGB++ 设计规范要求交易只有一个 `OP_RETURN`。参考合约提取承诺时只取第一个 `OP_RETURN`，忽略其后的同类输出。即使两种标记分别上链，把 `CKBP` 排在第二个也不构成符合 RGB++ 规范的联合交易。可以共用 Bitcoin 原始交易解析、txid 和 SPV 收录证明。[RGB++ 解锁规范](https://github.com/utxostack/RGBPlusPlus-design/blob/main/docs/lockscript-design-prd-en.md#cell-unlock-validation-process) ·[RGB++ 提取输出的源码](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/crates/core/src/bitcoin/utils.rs#L13-L25) · [RGB++ 复算承诺的源码](https://github.com/RGBPlusPlus/rgbpp/blob/0c30420bab9e3ce3b7008bcac3cf254adc20df42/contracts/rgbpp-lock/src/main.rs#L155-L258)

## 5. 版本切换与测试向量

**候选域名为 `ckb-btc/commit/v0`。** 相同 Cell、用途和收件人换域后会生成不同摘要，而 Bitcoin 输出仍使用相同 `CKBP` 标记。工具箱已公开的实现与样例按 `ckb-btc-poc/commit/v1` 核验。采用 v0 时，应在创建订单或局时用确定的合约版本或不可变条款选定唯一域；钱包、索引和合约按同一版本工作。已创建的 Cell 沿原规则办理交货、结算或退出。按序尝试两个域会抹掉版本边界。[工具箱既有实现与向量](https://github.com/EthanYuan/btc-ckb-kit/pull/10/files)

下面的离线向量中，CKB 交易哈希依次为字节 `00…1f`，输出序号为 1，生成区块哈希为 `20…3f`。收件 Script 的 `code_hash` 为 32 个 `44`，`hash_type` 为 `01`，`args` 为 20 个 `55`。两种付款用途均取 `pay_vout = 1`。同一输入在 v0 下应得以下十六进制摘要。

```text
purpose  commit
01  67b6ce3319d4a46945f9edf354f3a2ff6e176073e19b7cf0952206310b4a478b
02  2214884f134ae1d04b4ad14b837f84479c875e3499b477e60e39432d00fe7d8e
03  5d2d2d85c1d2a827b852a3fde2d93c417409ee09c1faba64fc52d9ec5eab5016
```

逐字节向量附有完整 Molecule Script、两种域的摘要、三份输出脚本、付款与前序交易、压缩公钥、签名和 BIP143 摘要。它用于离线核对字节和授权签名。链上收录、截止高度、CKB 交货及卖家取回须在各自合约中验收。[下载 JSON 向量](../vectors/cell-commitment-v0.json)
