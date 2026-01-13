#[allow(unused)]
mod pb;

use substreams_ethereum::pb::eth::v2::Block;

#[allow(unused_imports)]
use num_traits::cast::ToPrimitive;
use log::trace;
use crate::pb::sf::substreams::index::block::v1::{Transactions, Transaction, Call, Log};

fn to_hex<T: AsRef<[u8]>>(data: T) -> String {
    format!("0x{}", hex::encode(data))
}

substreams_ethereum::init!();

#[substreams::handlers::map]
fn map_my_data(blk: Block) -> Result<Transactions, substreams::errors::Error> {
    // Extract the transactions from the block.
    let mut transactions = Transactions::default();
    for trace in blk.transaction_traces {
        let calls = trace.calls.into_iter().map(|call| {
            let addr  = call.address;
            Call {
                pk: blk.number.to_string() + "-" + trace.index.to_string().as_str() + "-" + call.index.to_string().as_str(),
                address: to_hex(&addr),
                address_delegates_to: call.address_delegates_to.map(to_hex),
            }
        }).collect();

        let logs = trace.receipt.unwrap().logs.into_iter().map(|log| {
            Log {
                pk: blk.number.to_string() + "-" + trace.index.to_string().as_str() + "-" + log.index.to_string().as_str(),
                address: to_hex(log.address),
                topics: log.topics.into_iter().map(to_hex).collect(),
            }
        }).collect();

        let transaction = Transaction {
            block_hash: to_hex(&blk.hash),
            block_number: blk.number,
            trx_hash: to_hex(trace.hash),
            from: to_hex(trace.from),
            public_key: to_hex(trace.public_key),
            status: trace.status,
            calls,
            logs
        };
        transactions.transactions.push(transaction);
    }

    Ok(transactions)
}
