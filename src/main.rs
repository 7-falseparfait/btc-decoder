use bitcoin::Transaction;
use bitcoin::consensus::deserialize;
use hex;
use serde_json;

fn main() {
    let tx_hex = "01000000017b1eabe0209b1fe794124575ef807057c77ada2138ae4fa8d6c4de0398a14f3f000000006b483045022100886133c985a3e80e8a93b9b0f11583826e069d77352358254a80b1c56372d2c2022051734c6a20e9db4405c1086806c7431403935366134a362827362a33c2701021012102c0495308807e40971f46213e6870f70259e1cc621357363e93b3c1686057a84dffffffff0200ca9a3b00000000434104ae1a62fe09c5f51b13905f07f06b99a2f7159b2225f374cd378d71302fa28414e7aab37397f554a7df5f142c21c1b7303b8a0626f1baded5c72a704f7e6cd84cac00286bee0000000043410411db93e1dcdb8a016b49840f8c53bc1eb68a382e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf9744464f82e160bfa9b8b64f9d4c03f999b8643f656b412a3ac00000000";
    let tx_bytes = hex::decode(tx_hex).expect("failed to decode");
    let tx: Transaction = deserialize(&tx_bytes).expect("that wasn't a valid transaction");
    let json_output = serde_json::to_string(&tx).expect("failed to make a JSON");
    println!("{}", json_output)
}
