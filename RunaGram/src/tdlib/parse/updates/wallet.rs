use super::*;

pub(super) fn handle(val: &Value, events: &mut Vec<TdEvent>) -> bool {
    match val.get("@type").and_then(|v| v.as_str()) {
        Some("updateTonWalletState") => {
            if let Some(st) = val.get("state") {
                let address = st
                    .get("address")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let gram_amount = st
                    .get("gram_amount")
                    .and_then(|v| {
                        v.as_i64()
                            .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                    })
                    .unwrap_or(0);
                let is_being_created = st
                    .get("is_being_created")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let is_backup_enabled = st
                    .get("is_backup_enabled")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                crate::log::td(format!("ton wallet state: addr={address} gram={gram_amount} creating={is_being_created} backup={is_backup_enabled}"));
                events.push(TdEvent::TonWalletState(WalletStateInfo {
                    address,
                    gram_amount,
                    is_being_created,
                    is_backup_enabled,
                }));
            }
        }
        Some("tonWalletTransactions") => {
            let gram_amount = val
                .get("gram_amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            let mut txs = Vec::new();
            if let Some(arr) = val.get("transactions").and_then(|v| v.as_array()) {
                for tx in arr {
                    let id = tx
                        .get("id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let date = tx.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
                    let peer = tx
                        .get("peer_domain")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .or_else(|| tx.get("peer_address").and_then(|v| v.as_str()))
                        .unwrap_or("")
                        .to_string();
                    let ty = tx.get("type");
                    let ty_name = ty
                        .and_then(|t| t.get("@type"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let amount = ty
                        .and_then(|t| t.get("amount").or_else(|| t.get("price")))
                        .and_then(|v| {
                            v.as_i64()
                                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                        })
                        .unwrap_or(0);
                    let comment = ty
                        .and_then(|t| t.get("comment"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let kind = match ty_name {
                        "tonWalletTransactionTypeTransfer" => "Перевод",
                        "tonWalletTransactionTypeOnRampDeposit" => "Пополнение",
                        "tonWalletTransactionTypeNftTransfer" => "Перевод NFT",
                        "tonWalletTransactionTypeTelegramGiftTransfer" => "Подарок",
                        "tonWalletTransactionTypeTelegramGiftPurchase" => "Покупка подарка",
                        "tonWalletTransactionTypeTelegramGiftSale" => "Продажа подарка",
                        "tonWalletTransactionTypeStakingDeposit" => "Стейкинг",
                        "tonWalletTransactionTypeStakingWithdrawal" => "Вывод из стейкинга",
                        _ => "Операция",
                    }
                    .to_string();
                    txs.push(WalletTxItem {
                        id,
                        date,
                        peer,
                        amount,
                        kind,
                        comment,
                    });
                }
            }
            crate::log::td(format!("ton wallet txs: gram={gram_amount} count={}", txs.len()));
            events.push(TdEvent::TonWalletTransactions { gram_amount, txs });
        }
        Some("tonTransactions") => {
            let gram_amount = val
                .get("ton_amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            crate::log::td(format!("tonTransactions: ton_amount={gram_amount}"));
            if gram_amount > 0 {
                events.push(TdEvent::TonWalletTransactions {
                    gram_amount,
                    txs: Vec::new(),
                });
            }
        }
        Some("tonWalletStakingInfo") => {
            let annual_rate = val
                .get("annual_rate")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            let staked_amount = val
                .get("staked_amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            let expected_monthly = val
                .get("expected_monthly_profit_amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            let total_profit = val
                .get("total_profit_amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            events.push(TdEvent::TonWalletStaking(WalletStakingInfo {
                annual_rate,
                staked_amount,
                expected_monthly,
                total_profit,
            }));
        }
        Some("tonNfts") => {
            let mut nfts = Vec::new();
            if let Some(arr) = val.get("nfts").and_then(|v| v.as_array()) {
                for nft in arr {
                    let address = nft
                        .get("address")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let name = nft
                        .get("name")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .or_else(|| {
                            nft.get("gift")
                                .and_then(|g| g.get("title"))
                                .and_then(|v| v.as_str())
                        })
                        .unwrap_or("NFT")
                        .to_string();
                    let description = nft
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let thumb_file = nft
                        .get("thumbnail")
                        .and_then(|t| t.get("photo"))
                        .or_else(|| nft.get("image").and_then(|t| t.get("photo")))
                        .or_else(|| {
                            nft.get("sticker")
                                .and_then(|s| s.get("thumbnail"))
                                .and_then(|t| t.get("file"))
                        });
                    let (thumb_file_id, thumb_path, _) =
                        thumb_file.map(extract_td_file).unwrap_or((None, None, None));
                    nfts.push(WalletNftItem {
                        address,
                        name,
                        description,
                        thumb_file_id,
                        thumb_path,
                    });
                }
            }
            events.push(TdEvent::TonWalletNfts(nfts));
        }
        _ => return false,
    }
    true
}
