//! A simple wrapper around the `zkm_verifier` crate.

use wasm_bindgen::prelude::wasm_bindgen;
use zkm_verifier::{
    Groth16Verifier, PlonkVerifier, StarkVerifier, GROTH16_VK_BYTES, IMM_GROTH16_VK_BYTES,
    PART_STARK_VK_BYTES, PLONK_VK_BYTES,
};

/// Wrapper around [`zkm_verifier::StarkVerifier::verify`].
///
/// # Arguments
///
/// * `proof` - The proof bytes.
/// * `public_inputs` - The Ziren public inputs, which are committed by the guest as a bincode-serialized byte array.
///     For example:
///     ```
///     // Write the output of the program.
///     //
///     // Behind the scenes, this also compiles down to a system call which handles writing
///     // outputs to the prover.
///     // zkm_zkvm::io::commit(&block_hash);
///     ```
/// * `zkm_vk` - The Ziren vkey bytes.
///   This is generated in the following manner:
///     ```ignore
///     use zkm_sdk::ProverClient;
///     let client = ProverClient::new();
///     let (pk, vk) = client.setup(ELF);
///     ```
///
/// # Returns
///
/// Returns true if verification succeeds, or false if verification fails.
///
/// Compared to `verify_stark_proof()`, it performs a consistency check between
/// user-supplied public values and those committed in the proof.
#[wasm_bindgen]
pub fn verify_stark(proof: &[u8], public_inputs: &[u8], zkm_vk: &[u8]) -> bool {
    StarkVerifier::verify(proof, public_inputs, zkm_vk).is_ok()
}

/// Wrapper around [`zkm_verifier::StarkVerifier::verify`].
#[wasm_bindgen]
pub fn verify_stark_proof(proof: &[u8], zkm_vk: &[u8]) -> bool {
    StarkVerifier::verify_proof(proof, zkm_vk).is_ok()
}

/// Wrapper around [`zkm_verifier::Groth16Verifier::verify`].
///
/// We hardcode the Groth16 VK bytes to only verify Ziren proofs built in the
/// default (SHA256) wrap mode. The bundled `GROTH16_VK_BYTES` is version-bound:
/// proofs from a different Ziren circuit version fail the 4-byte VK-prefix
/// check. Proofs built in the `ZKM_IMM_WRAP_VK` mode use [`verify_groth16_imm`].
#[wasm_bindgen]
pub fn verify_groth16(proof: &[u8], public_inputs: &[u8], zkm_vk_hash: &str) -> bool {
    Groth16Verifier::verify(proof, public_inputs, zkm_vk_hash, *GROTH16_VK_BYTES).is_ok()
}

/// Wrapper around [`zkm_verifier::Groth16Verifier::verify_by_imm_groth16_vk`].
///
/// Verifies a Groth16 proof built in the `ZKM_IMM_WRAP_VK` mode against the
/// bundled immutable wrap VK and partial STARK VK of this Ziren version.
#[wasm_bindgen]
pub fn verify_groth16_imm(proof: &[u8], public_inputs: &[u8], zkm_vk_hash: &str) -> bool {
    Groth16Verifier::verify_by_imm_groth16_vk(
        proof,
        public_inputs,
        zkm_vk_hash,
        *IMM_GROTH16_VK_BYTES,
        *PART_STARK_VK_BYTES,
    )
    .is_ok()
}

/// Wrapper around [`zkm_verifier::PlonkVerifier::verify`].
///
/// We hardcode the Plonk VK bytes to only verify Ziren proofs.
#[wasm_bindgen]
pub fn verify_plonk(proof: &[u8], public_inputs: &[u8], zkm_vk_hash: &str) -> bool {
    PlonkVerifier::verify(proof, public_inputs, zkm_vk_hash, *PLONK_VK_BYTES).is_ok()
}
