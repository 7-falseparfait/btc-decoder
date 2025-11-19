use bitcoin::Transaction;
use bitcoin::consensus::deserialize;
use hex;
use serde_json;

fn decoderawtransaction(tx: &str) -> String {
    let tx_bytes = hex::decode(tx).expect("failed to decode");
    let tx_struct: Transaction = deserialize(&tx_bytes).expect("that wasn't a valid transaction");
    let json_output = serde_json::to_string(&tx_struct).expect("failed to make a JSON");
    json_output
}

fn main() {
    let decode_tx = decoderawtransaction(
        "010000000001011018e23321dce7e647b9a8f13962261217688cb1017e910a2912a2745813eb430000000000ffffffff014f9b00000000000017a914a02be37c0611ea6339146c261f46c836d6438a068702473044022034695003e824fecd7772a9193fd05c288c508f04245408153e0359accaa68aee022025981a51333f1836b6c00b2c66cc86f4f62999ccf00db20842193de23a38182f0121023e3d4ef61bf1b4ceeb01a9789b93b8844adbe6bc1c513484e8d98b938ad2370000000000",
    );
    println!("{}", decode_tx)
}
