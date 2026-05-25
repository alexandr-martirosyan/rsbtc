mod block;
mod blockchain;
mod transaction;

use std::collections::HashMap;
use crate::sha256::Hash;

pub use block::{Block, BlockHeader};
pub use blockchain::Blockchain;
pub use transaction::{Transaction, TransactionInput, TransactionOutput};

pub type UtxoMap = HashMap<Hash, (bool, TransactionOutput)>;
