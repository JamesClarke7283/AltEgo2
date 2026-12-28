//! Public ledgers.

use crate::model::*;

pub const PROVIDERS: &[&Provider] = &[&BLOCKCHAIR, &MEMPOOL, &ETHERSCAN, &TATUM, &CRYSTAL];

const UTXO: &str = "BTCAddress BCHAddress DogecoinAddress LTCAddress";
const TXS: &str = "BTCTransaction BCHTransaction DogecoinTransaction ETHTransaction LTCTransaction";
const UTXO_TXS: &str = "BTCTransaction BCHTransaction DogecoinTransaction LTCTransaction";
const BLOCKS: &str = "BTCBlock BCHBlock DogecoinBlock ETHBlock LTCBlock";
const HEIGHTS: &str = "BTCBlockHeight BCHBlockHeight DogecoinBlockHeight ETHBlockHeight LTCBlockHeight";

const A: &str = "/<entity|chain>/dashboards/address/<value>?limit=100";
const T: &str = "/<entity|chain>/dashboards/transaction/<value>";
const B: &str = "/<entity|chain>/dashboards/block/<value>?limit=100";
const BLOCK: &str = "data[].block : hash -> <entity|coin>Block | Height=id | Timestamp=time | Notes='{transaction_count} transactions'";
const HEIGHT: &str = "data[].block : id -> <entity|coin>BlockHeight | Timestamp=time";

/// `<entity|chain>` is the name the API uses for the node's currency and
/// `<entity|coin>` AltEgo's prefix for it, so one row serves every chain.
const BLOCKCHAIR: Provider = Provider {
    id: "blockchair",
    name: "Blockchair",
    about: "Bitcoin, Bitcoin Cash, Dogecoin, Ethereum and Litecoin. Often refuses requests without a key.",
    site: "https://blockchair.com/api/plans",
    base: "https://api.blockchair.com",
    query: "key=<key:api_key>",
    keys: &[key("api_key", "API key").optional()],
    gadgets: &[
        rest("Balance and activity", UTXO, A, "data[].address : type -> @self | Balance=balance | Balance (USD)=balance_usd | Received=received | Spent=spent | Transactions=transaction_count | First Seen=first_seen_receiving | Last Seen=last_seen_spending"),
        rest("Balance and activity", "ETHAddress", A, "data[].address : type -> @self | Balance (wei)=balance | Balance (USD)=balance_usd | Transactions=transaction_count | First Seen=first_seen_receiving | Last Seen=last_seen_spending"),
        rest("Transactions", UTXO, A, "data[].transactions -> <entity|coin>Transaction"),
        rest("Transactions", "ETHAddress", A, "data[].calls[] : transaction_hash -> ETHTransaction | Amount=value | Timestamp=time"),
        rest("Addresses it traded with", "ETHAddress", A, "data[].calls[] : sender -> ETHAddress ; data[].calls[] : recipient -> ETHAddress"),
        rest("Transaction details", TXS, T, "data[].transaction : hash -> @self | Amount=output_total | Value=value | Fee=fee | Timestamp=time | Block=block_id"),
        rest("Sending addresses", UTXO_TXS, T, "data[].inputs[] : recipient -> <entity|coin>Address | Notes='Sent {value}'"),
        rest("Receiving addresses", UTXO_TXS, T, "data[].outputs[] : recipient -> <entity|coin>Address | Notes='Received {value}'"),
        rest("Sending addresses", "ETHTransaction", T, "data[].transaction : sender -> ETHAddress | Notes='Sent {value} wei'"),
        rest("Receiving addresses", "ETHTransaction", T, "data[].transaction : recipient -> ETHAddress | Notes='Received {value} wei'"),
        rest("Earlier transactions (inputs)", UTXO_TXS, T, "data[].inputs[] : transaction_hash -> <entity|coin>Transaction | Amount=value | Timestamp=time"),
        rest("Later transactions (outputs)", UTXO_TXS, T, "data[].outputs[] : spending_transaction_hash -> <entity|coin>Transaction | Amount=value | Timestamp=spending_time"),
        rest("Block", TXS, T, "data[].transaction : block_id -> <entity|coin>BlockHeight | Timestamp=time"),
        rest("Block details", BLOCKS, B, "data[].block : hash -> @self | Height=id | Timestamp=time | Transactions=transaction_count | Miner=guessed_miner"),
        rest("Block height", BLOCKS, B, HEIGHT),
        rest("Transactions in this block", BLOCKS, B, "data[].transactions -> <entity|coin>Transaction"),
        rest("Block", HEIGHTS, B, BLOCK),
        rest("Transactions in this block", HEIGHTS, B, "data[].transactions -> <entity|coin>Transaction"),
        rest("Previous block", HEIGHTS, "/<entity|chain>/dashboards/block/<value|prev>?limit=1", HEIGHT),
        rest("Next block", HEIGHTS, "/<entity|chain>/dashboards/block/<value|next>?limit=1", HEIGHT),
    ],
    ..Provider::NEW
};

const MEMPOOL: Provider = Provider {
    id: "mempool",
    name: "mempool.space",
    about: "Open Bitcoin explorer without a key.",
    site: "https://mempool.space/docs/api/rest",
    base: "https://mempool.space/api",
    gadgets: &[
        rest("Balance", "BTCAddress", "/address/<value>", ". : address -> @self | Received (sat)=chain_stats.funded_txo_sum | Spent (sat)=chain_stats.spent_txo_sum | Transactions=chain_stats.tx_count"),
        rest("Latest transactions", "BTCAddress", "/address/<value>/txs", "[] : txid -> BTCTransaction | Fee=fee | Timestamp=status.block_time ~date"),
        rest("Addresses it sent to", "BTCAddress", "/address/<value>/txs", "[].vout[] : scriptpubkey_address -> BTCAddress"),
        rest("Addresses it received from", "BTCAddress", "/address/<value>/txs", "[].vin[].prevout : scriptpubkey_address -> BTCAddress"),
        rest("Transaction details", "BTCTransaction", "/tx/<value>", ". : txid -> @self | Fee=fee | Size=size | Block=status.block_height | Timestamp=status.block_time ~date"),
        rest("Sending addresses", "BTCTransaction", "/tx/<value>", "vin[].prevout : scriptpubkey_address -> BTCAddress | Notes='Sent {value} sat'"),
        rest("Receiving addresses", "BTCTransaction", "/tx/<value>", "vout[] : scriptpubkey_address -> BTCAddress | Notes='Received {value} sat'"),
        rest("Block", "BTCTransaction", "/tx/<value>", "status : block_hash -> BTCBlock | Height=block_height | Timestamp=block_time ~date"),
        rest("Previous block", "BTCBlock", "/block/<value>", "previousblockhash -> BTCBlock"),
    ],
    ..Provider::NEW
};

const SENT_TO: &str = "result[] : to -> ETHAddress | Notes='{tokenSymbol} {value} on {timeStamp}'";
const FROM: &str = "result[] : from -> ETHAddress | Notes='{tokenSymbol} {value} on {timeStamp}'";
const ETHERSCAN: Provider = Provider {
    id: "etherscan",
    name: "Etherscan",
    about: "Ethereum and compatible chains, with token transfers.",
    site: "https://etherscan.io/apidashboard",
    base: "https://api.etherscan.io/v2/api",
    query: "chainid=<key:chain=1>&apikey=<key:api_key>",
    keys: &[key("api_key", "API key"), key("chain", "Chain ID (1 = Ethereum)").plain().optional()],
    gadgets: &[
        rest("Balance", "ETHAddress", "?module=account&action=balance&address=<value>", ". : message -> @self | Balance (wei)=result"),
        rest("Transactions", "ETHAddress", "?module=account&action=txlist&sort=desc&page=1&offset=100&address=<value>", "result[] : hash -> ETHTransaction | Amount=value | Fee=gasPrice | Timestamp=timeStamp ~date"),
        rest("Internal transactions", "ETHAddress", "?module=account&action=txlistinternal&sort=desc&page=1&offset=100&address=<value>", "result[] : hash -> ETHTransaction | Amount=value | Timestamp=timeStamp ~date"),
        rest("Addresses it traded with", "ETHAddress", "?module=account&action=txlist&sort=desc&page=1&offset=100&address=<value>", "result[] : from -> ETHAddress | Notes='Sender' ; result[] : to -> ETHAddress | Notes='Recipient'"),
        rest("Token transfers (ERC-20)", "ETHAddress", "?module=account&action=tokentx&sort=desc&page=1&offset=100&address=<value>", "result[] : hash -> ETHTransaction | Amount='{value} {tokenSymbol}' | Timestamp=timeStamp ~date | Notes=tokenName"),
        rest("NFT transfers (ERC-721)", "ETHAddress", "?module=account&action=tokennfttx&sort=desc&page=1&offset=100&address=<value>", "result[] : hash -> ETHTransaction | Amount='{tokenSymbol} {tokenID}' | Timestamp=timeStamp ~date | Notes=tokenName"),
        rest("Multi-token transfers (ERC-1155)", "ETHAddress", "?module=account&action=token1155tx&sort=desc&page=1&offset=100&address=<value>", "result[] : hash -> ETHTransaction | Amount='{tokenValue} {tokenSymbol} {tokenID}' | Timestamp=timeStamp ~date | Notes=tokenName"),
        rest("Tokens it has used", "ETHAddress", "?module=account&action=tokentx&sort=desc&page=1&offset=100&address=<value>", "result[] : contractAddress -> ETHAddress | Owner='{tokenName} ({tokenSymbol})' | Notes='Token contract'"),
        rest("Token senders (ERC-20)", "ETHAddress", "?module=account&action=tokentx&sort=desc&page=1&offset=100&address=<value>", FROM),
        rest("Token recipients (ERC-20)", "ETHAddress", "?module=account&action=tokentx&sort=desc&page=1&offset=100&address=<value>", SENT_TO),
        rest("NFT senders (ERC-721)", "ETHAddress", "?module=account&action=tokennfttx&sort=desc&page=1&offset=100&address=<value>", FROM),
        rest("NFT recipients (ERC-721)", "ETHAddress", "?module=account&action=tokennfttx&sort=desc&page=1&offset=100&address=<value>", SENT_TO),
        rest("Multi-token senders (ERC-1155)", "ETHAddress", "?module=account&action=token1155tx&sort=desc&page=1&offset=100&address=<value>", FROM),
        rest("Multi-token recipients (ERC-1155)", "ETHAddress", "?module=account&action=token1155tx&sort=desc&page=1&offset=100&address=<value>", SENT_TO),
        rest("Transfers of one token (ERC-20)", "ETHAddress", "?module=account&action=tokentx&sort=desc&page=1&offset=100&address=<value>&contractaddress=<prop:Token Contract>", "result[] : hash -> ETHTransaction | Amount='{value} {tokenSymbol}' | Timestamp=timeStamp ~date").ask(&["Token Contract"]),
        rest("Transfers of one NFT collection (ERC-721)", "ETHAddress", "?module=account&action=tokennfttx&sort=desc&page=1&offset=100&address=<value>&contractaddress=<prop:Token Contract>", "result[] : hash -> ETHTransaction | Amount='{tokenSymbol} {tokenID}' | Timestamp=timeStamp ~date").ask(&["Token Contract"]),
        rest("Transfers of one multi-token (ERC-1155)", "ETHAddress", "?module=account&action=token1155tx&sort=desc&page=1&offset=100&address=<value>&contractaddress=<prop:Token Contract>", "result[] : hash -> ETHTransaction | Amount='{tokenValue} {tokenSymbol} {tokenID}' | Timestamp=timeStamp ~date").ask(&["Token Contract"]),
        rest("Balance of one token", "ETHAddress", "?module=account&action=tokenbalance&tag=latest&address=<value>&contractaddress=<prop:Token Contract>", ". : message -> @self | Token Balance=result").ask(&["Token Contract"]),
        rest("Token supply", "ETHAddress", "?module=stats&action=tokensupply&contractaddress=<value>", ". : message -> @self | Token Supply=result"),
        rest("Token details", "ETHAddress", "?module=token&action=tokeninfo&contractaddress=<value>", "result[] : tokenName -> @self | Token=tokenName | Symbol=symbol | Type=tokenType | Supply=totalSupply | Website=website | Description=description ; result[] : website -> URL ; result[] : email -> EmailAddress ; result[] : twitter -> URL ; result[] : telegram -> URL ; result[] : github -> URL"),
        rest("Contract details", "ETHAddress", "?module=contract&action=getsourcecode&address=<value>", "result[] : ContractName -> @self | Contract=ContractName | Compiler=CompilerVersion | Proxy=Proxy | Licence=LicenseType"),
        rest("Contract creator", "ETHAddress", "?module=contract&action=getcontractcreation&contractaddresses=<value>", "result[] : contractCreator -> ETHAddress | Notes='Created the contract' ; result[] : txHash -> ETHTransaction"),
        rest("Sender and recipient", "ETHTransaction", "?module=proxy&action=eth_getTransactionByHash&txhash=<value>", "result : from -> ETHAddress | Notes='Sender' ; result : to -> ETHAddress | Notes='Recipient'"),
        rest("Token movements", "ETHTransaction", "?module=proxy&action=eth_getTransactionReceipt&txhash=<value>", "result.logs[] : address -> ETHAddress | Notes='Token contract'"),
    ],
    ..Provider::NEW
};

const TT: &str = "/<entity|tatum>/transaction/<value>";
const TB: &str = "/<entity|tatum>/block/<value>";
const TATUM: Provider = Provider {
    id: "tatum",
    name: "Tatum",
    about: "Blockchain data for five currencies.",
    site: "https://dashboard.tatum.io/",
    base: "https://api.tatum.io/v3",
    headers: &[("x-api-key", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Balance", "BTCAddress DogecoinAddress LTCAddress", "/<entity|tatum>/address/balance/<value>", ". : incoming -> @self | Received=incoming | Spent=outgoing"),
        rest("Balance", "ETHAddress", "/ethereum/account/balance/<value>", ". : balance -> @self | Balance=balance"),
        rest("Transactions", UTXO, "/<entity|tatum>/transaction/address/<value>?pageSize=50", "[] : hash -> <entity|coin>Transaction | Fee=fee | Timestamp=time ~date"),
        rest("Transaction details", TXS, TT, ". : hash -> @self | Fee=fee | Block=blockNumber | Value=value | Timestamp=time ~date"),
        rest("Sending addresses", UTXO_TXS, TT, "inputs[].coin : address -> <entity|coin>Address | Notes='Sent {value}'"),
        rest("Receiving addresses", UTXO_TXS, TT, "outputs[] : address -> <entity|coin>Address | Notes='Received {value}'"),
        rest("Sending addresses", "ETHTransaction", TT, "from -> ETHAddress"),
        rest("Receiving addresses", "ETHTransaction", TT, "to -> ETHAddress"),
        rest("Earlier transactions (inputs)", UTXO_TXS, TT, "inputs[].prevout.hash -> <entity|coin>Transaction"),
        rest("Block", TXS, TT, "blockNumber -> <entity|coin>BlockHeight"),
        rest("Block details", BLOCKS, TB, ". : hash -> @self | Height=height | Timestamp=time ~date"),
        rest("Block", HEIGHTS, TB, ". : hash -> <entity|coin>Block | Height=height | Timestamp=time ~date"),
        rest("Transactions in this block", BLOCKS, TB, "txs[].hash -> <entity|coin>Transaction ; transactions[].hash -> <entity|coin>Transaction"),
        rest("Previous block", BLOCKS, TB, "prevBlock -> <entity|coin>Block ; parentHash -> <entity|coin>Block"),
        rest("Next block", HEIGHTS, "/<entity|tatum>/block/<value|next>", "hash -> <entity|coin>Block"),
        rest("Previous block", HEIGHTS, "/<entity|tatum>/block/<value|prev>", "hash -> <entity|coin>Block"),
    ],
    ..Provider::NEW
};

const CRYSTAL: Provider = Provider {
    id: "crystal",
    name: "Crystal Intelligence",
    about: "Who owns an address and how risky its money is. Amounts are in the smallest unit of the currency.",
    site: "https://crystalintelligence.com/",
    // One server per currency.
    base: "https://api<entity|coin|lower>.crystalblockchain.com",
    headers: &[("X-Auth-Apikey", "<key:api_key>")],
    keys: &[key("api_key", "API key")],
    gadgets: &[
        rest("Risk and activity", "BTCAddress BCHAddress ETHAddress LTCAddress", "/explorer/address/<value>", "data : address -> @self | Risk Score=riskscore.value | Balance=balance | Received=received | Transactions=n_tx | Status=status | First Seen=first_activity ~date | Last Seen=last_activity ~date"),
        rest("Owner", "BTCAddress BCHAddress ETHAddress LTCAddress", "/explorer/address/<value>", "data.owner : name -> CryptocurrencyOwner | Type=type | Crystal ID=slug"),
        rest("Largest transactions", "BTCAddress BCHAddress ETHAddress LTCAddress", "/explorer/address/<value>", "data.top_Txs[] : hash -> <entity|coin>Transaction | Timestamp=block_time ~date"),
        rest("Risk of this transaction", "BTCTransaction BCHTransaction ETHTransaction LTCTransaction", "/explorer/tx/<value>", "data : hash -> @self | Risk Score=riskscore.value | Amount=total_out | Timestamp=block_time ~date"),
        rest("Senders", "BTCTransaction BCHTransaction ETHTransaction LTCTransaction", "/explorer/tx/<value>", "data.inputs[] : address -> <entity|coin>Address | Owner=owner.name | Risk Score=riskscore | Notes='Sent {amount}'"),
        rest("Recipients", "BTCTransaction BCHTransaction ETHTransaction LTCTransaction", "/explorer/tx/<value>", "data.outputs[] : address -> <entity|coin>Address | Owner=owner.name | Risk Score=riskscore | Notes='Received {amount}'"),
        rest("About this owner", "CryptocurrencyOwner", "https://apiexpert.crystalblockchain.com/entity/one/<value>", "data : name -> @self | Type=type | Country=country | Risk Score=riskscore.value | Addresses=size | Status=status ; data.website -> URL"),
    ],
    ..Provider::NEW
};
