use aes::Aes128;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use cbc::cipher::{block_padding::Pkcs7, BlockEncryptMut, KeyIvInit};
use num_bigint::BigUint;
use num_traits::Num;
use rand::Rng;
use serde::Serialize;

const PRESET_KEY: &[u8; 16] = b"0CoN6T8%qNzyp%Tj";
const IV: &[u8; 16] = b"0102030405060708";
const MODULUS: &str = "00e0b509f6259df8642dbc35662901477df22677ec152b5ff68ace615bb7b725152b3ab17a876daa5aa76d2e417629ec4ee341f56135fccf695280104e0312ecbda92557c93870114af6c9d05c4f7f0c3685b7a46bee255932575cce10b424d813cfe4875d3e82047b97ddef52741d546b8e289dc6935b3ece0462db0a22b8e702";
const PUBEXP: &str = "010001";
const SECRET_CHARS: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789";

type Aes128CbcEnc = cbc::Encryptor<Aes128>;

#[derive(Debug, Serialize)]
pub struct WeapiForm {
    pub params: String,
    #[serde(rename = "encSecKey")]
    pub enc_sec_key: String,
}

pub fn weapi_encrypt<T: Serialize>(data: &T) -> Result<WeapiForm, serde_json::Error> {
    let text = serde_json::to_string(data)?;
    let secret = random_secret();
    let first = aes_encrypt(text.as_bytes(), PRESET_KEY);
    let params = aes_encrypt(first.as_bytes(), secret.as_bytes());
    Ok(WeapiForm {
        params,
        enc_sec_key: rsa_encrypt(&secret),
    })
}

fn aes_encrypt(data: &[u8], key: &[u8]) -> String {
    let ciphertext = Aes128CbcEnc::new(key.into(), IV.into()).encrypt_padded_vec_mut::<Pkcs7>(data);
    STANDARD.encode(ciphertext)
}

fn rsa_encrypt(secret: &str) -> String {
    let reversed: Vec<u8> = secret.bytes().rev().collect();
    let n = BigUint::from_str_radix(MODULUS, 16).expect("modulus");
    let e = BigUint::from_str_radix(PUBEXP, 16).expect("exponent");
    let m = BigUint::from_bytes_be(&reversed);
    let c = m.modpow(&e, &n);
    let mut hex = c.to_str_radix(16);
    while hex.len() < 256 {
        hex.insert(0, '0');
    }
    hex
}

fn random_secret() -> String {
    let mut rng = rand::thread_rng();
    (0..16)
        .map(|_| SECRET_CHARS[rng.gen_range(0..SECRET_CHARS.len())] as char)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn weapi_form_has_expected_shape() {
        let form = weapi_encrypt(&json!({ "type": 1 })).unwrap();
        assert!(!form.params.is_empty());
        let decoded = STANDARD.decode(&form.params).unwrap();
        assert_eq!(decoded.len() % 16, 0);
        assert_eq!(form.enc_sec_key.len(), 256);
        assert!(form.enc_sec_key.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
