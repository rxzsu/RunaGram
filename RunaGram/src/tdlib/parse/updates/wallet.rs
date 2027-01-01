use super::*;

pub(super) fn handle(val: &Value, events: &mut Vec<TdEvent>) -> bool {
    match val.get("@type").and_then(|v| v.as_str()) {
        Some("updateOwnedStarCount") => {
            if let Some(sa) = val.get("star_amount") {
                let star_count = sa.get("star_count").and_then(|v| v.as_i64()).unwrap_or(0);
                let nanostar_count = sa.get("nanostar_count").and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                events.push(TdEvent::OwnedStarCount {
                    star_count,
                    nanostar_count,
                });
            }
        }
        Some("starTransactions") => {
            let extra = val.get("@extra").and_then(|v| v.as_str()).unwrap_or("");
            let (star_count, nanostar_count, items) = parse_star_transactions(val);
            if let Some(rest) = extra.strip_prefix("chstar_tx:")
                && let Some((cid_s, _dir)) = rest.split_once(':')
                && let Ok(chat_id) = cid_s.parse::<i64>()
            {
                events.push(TdEvent::ChannelStarTransactionsLoaded { chat_id, items });
            } else {
                let direction = extra
                    .strip_prefix("stars_tx:")
                    .and_then(|s| s.parse::<u8>().ok())
                    .unwrap_or(0);
                events.push(TdEvent::StarTransactionsLoaded {
                    direction,
                    star_count,
                    nanostar_count,
                    items,
                });
            }
        }
        Some("starSubscriptions") => {
            let mut subs = Vec::new();
            if let Some(arr) = val.get("subscriptions").and_then(|v| v.as_array()) {
                for s in arr {
                    let id = s.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let chat_id = s.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0);
                    let expiration_date = s.get("expiration_date").and_then(|v| v.as_i64()).unwrap_or(0);
                    let is_canceled = s.get("is_canceled").and_then(|v| v.as_bool()).unwrap_or(false);
                    let star_count = s
                        .get("pricing")
                        .and_then(|p| p.get("star_count"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(0);
                    subs.push(StarSubscriptionItem {
                        id,
                        chat_id,
                        expiration_date,
                        is_canceled,
                        star_count,
                    });
                }
            }
            events.push(TdEvent::StarSubscriptionsLoaded(subs));
        }
        Some("updateOwnedGramCount") => {
            let gram_amount = val
                .get("gram_amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            events.push(TdEvent::OwnedGramCount(gram_amount));
        }
        Some("tonWalletSecretPhrase") => {
            // Never log the secret phrase.
            let phrase = val
                .get("secret_phrase")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            events.push(TdEvent::TonWalletSecretPhrase(phrase));
        }
        Some("updateTonWalletState") => {
            if let Some(st) = val.get("state") {
                let address = st
                    .get("address")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let public_key_b64 = st
                    .get("public_key")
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
                let can_enable_backup = st
                    .get("can_enable_backup")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let can_export_phrase = st
                    .get("can_export_phrase")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                crate::log::td(format!(
                    "ton wallet state: addr={address} gram={gram_amount} creating={is_being_created} backup={is_backup_enabled} can_backup={can_enable_backup} can_export={can_export_phrase}"
                ));
                events.push(TdEvent::TonWalletState(WalletStateInfo {
                    address,
                    public_key_b64,
                    gram_amount,
                    is_being_created,
                    is_backup_enabled,
                    can_enable_backup,
                    can_export_phrase,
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
                    let fee_amount = tx
                        .get("fee_amount")
                        .and_then(|v| {
                            v.as_i64()
                                .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                        })
                        .unwrap_or(0);
                    let is_spam = tx
                        .get("is_suspected_spam")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let is_failed = tx
                        .get("state")
                        .and_then(|s| s.get("@type"))
                        .and_then(|v| v.as_str())
                        == Some("tonWalletTransactionStateFailed");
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
                        .and_then(|t| {
                            t.get("amount")
                                .or_else(|| t.get("refund_amount"))
                                .or_else(|| t.get("price"))
                        })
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
                        "tonWalletTransactionTypeTelegramGiftListing" => "Выставление подарка",
                        "tonWalletTransactionTypeTelegramGiftDelisting" => "Снятие с продажи",
                        "tonWalletTransactionTypeTelegramGiftOfferCreation" => "Оффер на подарок",
                        "tonWalletTransactionTypeTelegramGiftOfferAcceptance" => "Принятие оффера",
                        "tonWalletTransactionTypeTelegramGiftOfferCancellation" => "Отмена оффера",
                        "tonWalletTransactionTypeTelegramGiftOfferDecline" => "Отклонение оффера",
                        "tonWalletTransactionTypeTelegramGiftOfferExpiration" => "Истечение оффера",
                        "tonWalletTransactionTypeStakingDeposit" => "Стейкинг",
                        "tonWalletTransactionTypeStakingWithdrawal" => "Вывод из стейкинга",
                        "tonWalletTransactionTypeStakingWithdrawalRequest" => "Запрос вывода",
                        "tonWalletTransactionTypeKeyChange" => "Смена ключа",
                        _ => "Операция",
                    }
                    .to_string();
                    txs.push(WalletTxItem {
                        id,
                        date,
                        peer,
                        amount,
                        fee_amount,
                        is_failed,
                        is_spam,
                        kind,
                        comment,
                    });
                }
            }
            crate::log::td(format!("ton wallet txs: gram={gram_amount} count={}", txs.len()));
            events.push(TdEvent::TonWalletTransactions { gram_amount, txs });
        }
        Some("tonTransactions") => {
            // Revenue/fragment transactions (td_api.tl:2425) use `gram_amount`, not `ton_amount`,
            // and must not overwrite the TON wallet transaction history.
            let gram_amount = val
                .get("gram_amount")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
                })
                .unwrap_or(0);
            let tx_count = val
                .get("transactions")
                .and_then(|v| v.as_array())
                .map_or(0, |a| a.len());
            crate::log::td(format!(
                "tonTransactions: gram_amount={gram_amount} count={tx_count}"
            ));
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

fn parse_star_transactions(val: &Value) -> (i64, i32, Vec<StarTransactionItem>) {
    let sa = val.get("star_amount");
    let star_count = sa
        .and_then(|x| x.get("star_count"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let nanostar_count = sa
        .and_then(|x| x.get("nanostar_count"))
        .and_then(|v| v.as_i64())
        .unwrap_or(0) as i32;
    let mut items = Vec::new();
    let sender_peer = |v: Option<&Value>| -> (i64, i64) {
        let Some(ms) = v else {
            return (0, 0);
        };
        match ms.get("@type").and_then(|t| t.as_str()) {
            Some("messageSenderUser") => {
                (ms.get("user_id").and_then(|v| v.as_i64()).unwrap_or(0), 0)
            }
            Some("messageSenderChat") => {
                (0, ms.get("chat_id").and_then(|v| v.as_i64()).unwrap_or(0))
            }
            _ => (0, 0),
        }
    };
    if let Some(arr) = val.get("transactions").and_then(|v| v.as_array()) {
        for tx in arr {
            let id = tx.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            let t_sa = tx.get("star_amount");
            let t_stars = t_sa
                .and_then(|x| x.get("star_count"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0);
            let t_nano = t_sa
                .and_then(|x| x.get("nanostar_count"))
                .and_then(|v| v.as_i64())
                .unwrap_or(0) as i32;
            let date = tx.get("date").and_then(|v| v.as_i64()).unwrap_or(0);
            let is_refund = tx.get("is_refund").and_then(|v| v.as_bool()).unwrap_or(false);
            let ty = tx.get("type");
            let ttype = ty
                .and_then(|t| t.get("@type"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let (label, title_is_action) = match ttype {
                "starTransactionTypeGiftPurchase" => ("Подарок", false),
                "starTransactionTypeGiftSale" => ("Продажа подарка", true),
                "starTransactionTypeUpgradedGiftPurchase" => ("NFT-подарок", false),
                "starTransactionTypeUpgradedGiftSale" => ("Продажа NFT-подарка", true),
                "starTransactionTypeGiftTransfer" => ("Передача подарка", false),
                "starTransactionTypeGiftAuctionBid" => ("Ставка на аукционе подарков", false),
                "starTransactionTypeGiftUpgrade" => ("Улучшение подарка", false),
                "starTransactionTypeTelegramBotPurchase" => ("Покупка в приложении", true),
                "starTransactionTypeBotInvoiceSale" => ("Оплата счёта бота", true),
                "starTransactionTypeBotPaidMediaSale" => ("Покупка медиаконтента", true),
                "starTransactionTypeBotSubscriptionSale" => ("Покупка подписки", true),
                "starTransactionTypePaidMessageSend" => ("Платное сообщение", false),
                "starTransactionTypePaidMessageReceive" => ("Платное сообщение", false),
                "starTransactionTypeChannelPaidMediaPurchase" => ("Покупка медиаконтента", true),
                "starTransactionTypeChannelPaidMediaSale" => ("Покупка медиаконтента", true),
                "starTransactionTypeChannelSubscriptionPurchase" => ("Покупка подписки", true),
                "starTransactionTypeChannelSubscriptionSale" => ("Покупка подписки", true),
                "starTransactionTypeChannelPaidReactionSend" => ("Звёздная реакция", false),
                "starTransactionTypeChannelPaidReactionReceive" => ("Звёздная реакция", false),
                "starTransactionTypeSuggestedPostPaymentSend" => ("Оплата поста", false),
                "starTransactionTypeSuggestedPostPaymentReceive" => ("Оплата поста", false),
                "starTransactionTypeAffiliateProgramCommission" => ("Партнёрская программа", false),
                "starTransactionTypeFragmentDeposit" => ("Пополнение", false),
                "starTransactionTypeAppStoreDeposit" => ("Пополнение (App Store)", false),
                "starTransactionTypeGooglePlayDeposit" => ("Пополнение (Google Play)", false),
                "starTransactionTypePremiumBotDeposit" => ("Пополнение", false),
                "starTransactionTypeUserDeposit" => ("Пополнение", false),
                "starTransactionTypeGiveawayDeposit" => ("Розыгрыш звёзд", false),
                "starTransactionTypeFragmentWithdrawal" => ("Вывод через Fragment", false),
                "starTransactionTypeTelegramAdsWithdrawal" => ("Вывод в Telegram Ads", false),
                _ if t_stars >= 0 => ("Зачисление", false),
                _ => ("Списание", false),
            };
            let label = label.to_string();
            // Who paid / received: explicit user_id, sender_id or owner_id.
            let (mut peer_user_id, mut peer_chat_id) = (0i64, 0i64);
            if let Some(uid) = ty.and_then(|t| t.get("user_id")).and_then(|v| v.as_i64()) {
                peer_user_id = uid;
            }
            if peer_user_id == 0
                && let (u, c) = sender_peer(ty.and_then(|t| t.get("sender_id")))
            {
                peer_user_id = u;
                peer_chat_id = c;
            }
            if peer_user_id == 0 && peer_chat_id == 0 {
                let (u, c) = sender_peer(ty.and_then(|t| t.get("owner_id")));
                peer_user_id = u;
                peer_chat_id = c;
            }
            items.push(StarTransactionItem {
                id,
                star_count: t_stars,
                nanostar_count: t_nano,
                date,
                label,
                is_refund,
                peer_user_id,
                peer_chat_id,
                title_is_action,
            });
        }
    }
    (star_count, nanostar_count, items)
}
