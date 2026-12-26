use crate::*;

fn test_seed(fill: u8, len: usize) -> Vec<u8> {
    let mut v = vec![0u8; len];
    let mut i = 0usize;
    while i < len {
        v[i] = fill.wrapping_add(i as u8);
        i += 1;
    }
    return v;
}

#[test]
fn test_mlkem() {
    let params_list = [
        Parameters::ML_KEM_512,
        Parameters::ML_KEM_768,
        Parameters::ML_KEM_1024,
    ];
    let mut idx = 0usize;
    while idx < params_list.len() {
        let params = params_list[idx];
        let mut decaps_key = Decapsulation_Key::default();
        assert!(
            decapsulation_key_generate(&mut decaps_key, params),
            "{:?}: decapsulation_key_generate",
            params
        );

        let mut ek_bytes = vec![0u8; ENCAPSULATION_KEY_SIZES[params as usize]];
        decapsulation_key_encaps_bytes(&decaps_key, &mut ek_bytes);

        let mut bob_shared_secret = [0u8; SHARED_SECRET_SIZE];
        let mut ciphertext = vec![0u8; CIPHERTEXT_SIZES[params as usize]];
        assert!(
            encaps(params, &ek_bytes, &mut bob_shared_secret, &mut ciphertext),
            "{:?}: encaps",
            params
        );

        let mut alice_shared_secret = [0u8; SHARED_SECRET_SIZE];
        assert!(
            decaps(&decaps_key, &ciphertext, &mut alice_shared_secret),
            "{:?}: decaps",
            params
        );

        assert!(
            alice_shared_secret == bob_shared_secret,
            "{:?}: shared secret mismatch",
            params
        );
        decapsulation_key_clear(&mut decaps_key);
        idx += 1;
    }
    return;
}

// test_deterministic_keygen_roundtrip exercises the seed-based keygen path (which the Wycheproof keygen corpus drives) for every parameter set.
#[test]
fn test_deterministic_keygen_roundtrip() {
    let params_list = [
        Parameters::ML_KEM_512,
        Parameters::ML_KEM_768,
        Parameters::ML_KEM_1024,
    ];
    let mut idx = 0usize;
    while idx < params_list.len() {
        let params = params_list[idx];
        let seed = test_seed(0x11 + idx as u8, DECAPSULATION_KEY_SEED_SIZE);
        let mut dk = Decapsulation_Key::default();
        assert!(
            decapsulation_key_set_bytes(&mut dk, params, &seed),
            "{:?}: set seed",
            params
        );
        assert!(
            decapsulation_key_params(&dk) == params,
            "{:?}: params mismatch",
            params
        );
        assert!(
            decapsulation_key_size(&dk) == DECAPSULATION_KEY_SEED_SIZE,
            "{:?}: seed size mismatch",
            params
        );

        let mut seed_out = [0u8; DECAPSULATION_KEY_SEED_SIZE];
        decapsulation_key_bytes(&dk, &mut seed_out);
        assert!(seed_out == seed[..], "{:?}: seed roundtrip", params);

        let mut ek_bytes = vec![0u8; ENCAPSULATION_KEY_SIZES[params as usize]];
        decapsulation_key_encaps_bytes(&dk, &mut ek_bytes);

        let mut ek = Encapsulation_Key::default();
        assert!(
            encapsulation_key_set_bytes(&mut ek, params, &ek_bytes),
            "{:?}: set ek",
            params
        );
        assert!(
            encapsulation_key_params(&ek) == params,
            "{:?}: ek params mismatch",
            params
        );
        assert!(
            encapsulation_key_size(&ek) == ENCAPSULATION_KEY_SIZES[params as usize],
            "{:?}: ek size mismatch",
            params
        );

        let mut ek_again = vec![0u8; ENCAPSULATION_KEY_SIZES[params as usize]];
        encapsulation_key_bytes(&ek, &mut ek_again);
        assert!(ek_again == ek_bytes, "{:?}: ek roundtrip", params);

        let mut expanded = vec![0u8; DECAPSULATION_KEY_EXPANDED_SIZES[params as usize]];
        decapsulation_key_expanded_bytes(&dk, &mut expanded);
        let mut expanded2 = vec![0u8; DECAPSULATION_KEY_EXPANDED_SIZES[params as usize]];
        decapsulation_key_expanded_bytes(&dk, &mut expanded2);
        assert!(expanded == expanded2, "{:?}: expanded key unstable", params);

        let mut ek_from_dk = Encapsulation_Key::default();
        encapsulation_key_set_decaps(&mut ek_from_dk, &dk);
        let mut ek_from_dk_bytes = vec![0u8; ENCAPSULATION_KEY_SIZES[params as usize]];
        encapsulation_key_bytes(&ek_from_dk, &mut ek_from_dk_bytes);
        assert!(
            ek_from_dk_bytes == ek_bytes,
            "{:?}: encapsulation_key_set_decaps mismatch",
            params
        );

        decapsulation_key_clear(&mut dk);
        encapsulation_key_clear(&mut ek);
        encapsulation_key_clear(&mut ek_from_dk);
        idx += 1;
    }
    return;
}

// test_malformed_inputs exercises the invalid-length and non-canonical-key rejection paths corresponding to malformed Wycheproof vectors.
#[test]
fn test_malformed_inputs() {
    let params = Parameters::ML_KEM_512;
    let seed = test_seed(0x42, DECAPSULATION_KEY_SEED_SIZE);
    let mut dk = Decapsulation_Key::default();

    // Invalid parameter and seed lengths.
    assert!(
        !decapsulation_key_set_bytes(&mut dk, Parameters::Invalid, &seed),
        "invalid parameter set must fail"
    );
    assert!(
        !decapsulation_key_set_bytes(&mut dk, params, &seed[..63]),
        "short seed must fail"
    );
    assert!(
        decapsulation_key_set_bytes(&mut dk, params, &seed[..]),
        "valid seed must succeed"
    );

    let mut ek_bytes = vec![0u8; ENCAPSULATION_KEY_SIZES[params as usize]];
    decapsulation_key_encaps_bytes(&dk, &mut ek_bytes);

    let mut ek = Encapsulation_Key::default();
    assert!(
        !encapsulation_key_set_bytes(&mut ek, Parameters::Invalid, &ek_bytes),
        "invalid parameter set must fail"
    );
    assert!(
        !encapsulation_key_set_bytes(&mut ek, params, &ek_bytes[..ek_bytes.len() - 1]),
        "short encapsulation key must fail"
    );
    assert!(
        !encaps_ek_raw_bytes(
            params,
            &ek_bytes[..ek_bytes.len() - 1],
            &mut [0u8; SHARED_SECRET_SIZE],
            &mut [0u8; 768]
        ),
        "encaps with malformed key must fail"
    );

    // Non-canonical 12-bit coefficient (>= q) in the first packed polynomial.
    let mut bad_ek = ek_bytes.clone();
    bad_ek[0] = 0x01;
    bad_ek[1] = (bad_ek[1] & 0xf0) | 0x0d;
    assert!(
        !encapsulation_key_set_bytes(&mut ek, params, &bad_ek),
        "non-canonical encapsulation key must fail"
    );
    assert!(
        encapsulation_key_params(&ek) == Parameters::Invalid,
        "failed set_bytes must clear the encapsulation key"
    );

    // A bad ciphertext length returns false; an uninitialized key returns false even with a valid-length ciphertext.
    let ct_len = CIPHERTEXT_SIZES[params as usize];
    let mut shared = [0u8; SHARED_SECRET_SIZE];
    let mut ct = vec![0u8; ct_len];
    assert!(
        !decaps(&dk, &ct[..ct_len - 1], &mut shared),
        "short ciphertext must fail"
    );
    let empty_dk = Decapsulation_Key::default();
    assert!(
        !decaps(&empty_dk, &ct, &mut shared),
        "uninitialized decapsulation key must fail"
    );

    // Shared-secret size is enforced for encaps_ek as an assertion.
    assert!(
        decapsulation_key_set_bytes(&mut dk, params, &seed),
        "valid seed must succeed"
    );
    decapsulation_key_encaps_bytes(&dk, &mut ek_bytes);
    assert!(
        encapsulation_key_set_bytes(&mut ek, params, &ek_bytes),
        "valid ek must succeed"
    );
    let mut bob = [0u8; SHARED_SECRET_SIZE];
    assert!(
        encaps_ek(&ek, &mut bob, &mut ct),
        "encaps_ek with valid key must succeed"
    );
    decapsulation_key_clear(&mut dk);
    encapsulation_key_clear(&mut ek);
    return;
}

// test_implicit_rejection checks that a valid-length tampered ciphertext still returns true from decaps but yields a different shared secret, as required by ML-KEM's implicit rejection mechanism.
#[test]
fn test_implicit_rejection() {
    let params = Parameters::ML_KEM_768;
    let seed = test_seed(0x24, DECAPSULATION_KEY_SEED_SIZE);
    let mut dk = Decapsulation_Key::default();
    assert!(
        decapsulation_key_set_bytes(&mut dk, params, &seed),
        "set seed"
    );

    let mut ek_bytes = vec![0u8; ENCAPSULATION_KEY_SIZES[params as usize]];
    decapsulation_key_encaps_bytes(&dk, &mut ek_bytes);
    let mut bob = [0u8; SHARED_SECRET_SIZE];
    let mut ct = vec![0u8; CIPHERTEXT_SIZES[params as usize]];
    assert!(
        encaps(params, &ek_bytes, &mut bob, &mut ct),
        "encaps must succeed"
    );

    let mut tampered = ct.clone();
    tampered[0] ^= 0x01;
    let mut alice = [0u8; SHARED_SECRET_SIZE];
    assert!(
        decaps(&dk, &tampered, &mut alice),
        "valid-length tampered ciphertext must return true"
    );
    assert!(
        alice != bob,
        "implicit rejection must produce a different shared secret"
    );

    decapsulation_key_clear(&mut dk);
    return;
}

fn hex_nibble(c: u8) -> u8 {
    if c.is_ascii_digit() {
        return c - b'0';
    }
    if c.is_ascii_lowercase() && c <= b'f' {
        return c - b'a' + 10;
    }
    if c.is_ascii_uppercase() && c <= b'F' {
        return c - b'A' + 10;
    }
    panic!("invalid hex digit");
}

fn hex_decode(s: &str) -> Vec<u8> {
    let bytes = s.as_bytes();
    assert!((bytes.len() & 1) == 0, "hex decode: odd length");
    let mut out = Vec::with_capacity(bytes.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = hex_nibble(bytes[i]);
        let lo = hex_nibble(bytes[i + 1]);
        out.push((hi << 4) | lo);
        i += 2;
    }
    return out;
}

#[test]
fn test_wycheproof_mlkem_512_vectors() {
    const KEYGEN_SEED: &str = "7c9935a0b07694aa0c6d10e4db6b1add2fd81a25ccb148032dcd739936737f2d8626ed79d451140800e03b59b956f8210e556067407d13dc90fa9e8b872bfb8f";
    const KEYGEN_EK: &str = "400865ed10b619aa5811139bc086825782b2b7124f757c83ae794444bc78a47896acf1262c81351077893bfc56f90449c2fa5f6e586dd37c0b9b581992638cb7e7bcbbb99afe4781d80a50e69463fbd988722c3635423e27466c71dcc674527ccd728968cbcdc00c5c9035bb0af2c9922c7881a41dd2875273925131230f6ca59e9136b39f956c93b3b2d14c641b089e07d0a840c893ecd76bbf92c805456668d07c621491c5c054991a656f511619556eb97782e27a3c785124c70b0daba6c624d18e0f9793f96ba9e1599b17b30dccc0b4f3766a07b23b257309cd76aba072c2b9c9744394c6ab9cb6c54a97b5c57861a58dc0a03519832ee32a07654a070c0c8c4e8648addc355f274fc6b92a087b3f9751923e44274f858c49caba72b65851b3adc48936955097cad9553f5a263f1844b52a020ff7ca89e881a01b95d957a3153c0a5e0a1ccd66b1821a2b8632546e24c7cbbc4cb08808cac37f7da6b16f8aced052cdb2564948f1ab0f768a0d3286ccc7c3749c63c781530fa1ae670542855004a645b522881ec1412bdae342085a9dd5f8126af96bbdb0c1af69a15562cb2a155a100309d1b641d08b2d4ed17bfbf0bc04265f9b10c108f850309504d772811bba8e2be16249aa737d879fc7fb255ee7a6a0a753bd93741c61658ec074f6e002b019345769113cc013ff7494ba8378b11a172260aaa53421bde03a35589d57e322fefa4100a4743926ab7d62258b87b31ccbb5e6b89cb10b271aa05d994bb5708b23ab327ecb93c0f3156869f0883da2064f795e0e2ab7d3c64d61d2303fc3a29e1619923ca801e59fd752ca6e7649d303c9d20788e1214651b06995eb260c929a1344a849b25ca0a01f1eb52913686bba619e23714464031a78439287fca78f4c0476223eea61b7f25a7ce42cca901b2aea129817894ba3470823854f3e5b28d86ba979e54671862d90470b1e7838972a81a48107d6ac0611406b21fbcce1db7702ea9dd6ba6e40527b9dc663f3c93bad056dc28511f66c3e0b928db8879d22c592685cc775a6cd574ac3bce3b27591c821929076358a2200b377365f7efb9e40c3bf0ff0432986ae4bc1a242ce9921aa9e22448819585dea308eb039";
    const KEYGEN_EXPANDED_DK: &str = "9cda1686a3396a7c109b415289f56a9ec44cd5b9b674c38a3bbab30a2c90f00437a264b0be9a1e8ba887d3c3b100898054272f941c88a1f208f1c914f964c1aad613a6a84f88e42d3556835fb161fdc5cd15a3bc7e74b6f2612fa8271c7ea112b05c2a36cc707ce38d5d1acc5115462a8c1aabf07276c72318337f74b5cbefea7a803790bc0393f3a54c724a5765a48f296b03f484376023626930222704c08fd3bc729315d1fc70eb7975a97b9deed162f486bbc64a097111952d89b57d765e8a991a2e564206ea7bf5e4007a66358831ca0e34b2f6a84d10f79c477cb66a8a952569367388130d7b974a63aa51996c97709bb8eabc94e6a535d792d2905474952d6b8c2222b2ae56dc66fb0461192066cddb43ec05984fb4982649771397c6a8379f3b5643069848875919e89cc439a3be2f081490f341bd1240add80ddb8c9963b47a2a0992290338da9c3b725c6da44718c01046812562afb084837acb3c575e4f93936c352ac0e70aa3845ee485296e6b02de0b47b5c4c96b0b7cf94c4abe95486153118e43c2b9c84d9da91c6c5acd5a57002d058497992799e5ba1ce6c25eb29844d858ba1c37850c0c2f57c60de37f77c082ec14494eba288a65915116c20a325de31aaadd680db19c0cfcc3460f0aa01a87a6a580c6ca291faef0ccc49b76a8dac4f9d41640509dbd0b4045c1530ed34755d47462700f2a8caf9680a6d7e38a7e2a63e937650a23306d855da2a2b7ef505ca596ab0485013ea927c7342343613643ba4007d6c874b980c79c3aa1c74f8581c34849b36ea79815fbb4ccf9610583081d7c5b4409b8d0531c04bcaf7cc751103a5fd1ba4470833e89775aded970b5471859250fe7267105835f390030c5e7cd3f961019eaaea23777d347bb2adcb673c02034f394342271bcea6414e546c3b20bd57481c7ea14c77c388cc86251c12558b100f8c5b3d03ca2c70713909659c8ba26d0d1765e0bc823d68ca5570de600cd0941725d386e14c1012df5951beb8d8281a4f6815d3760b764295ad0406c2bf7928ad65032b65f14b77ccb8917c93a29d6287d8a6062399cb6400865ed10b619aa5811139bc086825782b2b7124f757c83ae794444bc78a47896acf1262c81351077893bfc56f90449c2fa5f6e586dd37c0b9b581992638cb7e7bcbbb99afe4781d80a50e69463fbd988722c3635423e27466c71dcc674527ccd728968cbcdc00c5c9035bb0af2c9922c7881a41dd2875273925131230f6ca59e9136b39f956c93b3b2d14c641b089e07d0a840c893ecd76bbf92c805456668d07c621491c5c054991a656f511619556eb97782e27a3c785124c70b0daba6c624d18e0f9793f96ba9e1599b17b30dccc0b4f3766a07b23b257309cd76aba072c2b9c9744394c6ab9cb6c54a97b5c57861a58dc0a03519832ee32a07654a070c0c8c4e8648addc355f274fc6b92a087b3f9751923e44274f858c49caba72b65851b3adc48936955097cad9553f5a263f1844b52a020ff7ca89e881a01b95d957a3153c0a5e0a1ccd66b1821a2b8632546e24c7cbbc4cb08808cac37f7da6b16f8aced052cdb2564948f1ab0f768a0d3286ccc7c3749c63c781530fa1ae670542855004a645b522881ec1412bdae342085a9dd5f8126af96bbdb0c1af69a15562cb2a155a100309d1b641d08b2d4ed17bfbf0bc04265f9b10c108f850309504d772811bba8e2be16249aa737d879fc7fb255ee7a6a0a753bd93741c61658ec074f6e002b019345769113cc013ff7494ba8378b11a172260aaa53421bde03a35589d57e322fefa4100a4743926ab7d62258b87b31ccbb5e6b89cb10b271aa05d994bb5708b23ab327ecb93c0f3156869f0883da2064f795e0e2ab7d3c64d61d2303fc3a29e1619923ca801e59fd752ca6e7649d303c9d20788e1214651b06995eb260c929a1344a849b25ca0a01f1eb52913686bba619e23714464031a78439287fca78f4c0476223eea61b7f25a7ce42cca901b2aea129817894ba3470823854f3e5b28d86ba979e54671862d90470b1e7838972a81a48107d6ac0611406b21fbcce1db7702ea9dd6ba6e40527b9dc663f3c93bad056dc28511f66c3e0b928db8879d22c592685cc775a6cd574ac3bce3b27591c821929076358a2200b377365f7efb9e40c3bf0ff0432986ae4bc1a242ce9921aa9e22448819585dea308eb03950c8dd152a4531aab560d2fc7ca9a40ad8af25ad1dd08c6d79afe4dd4d1eee5a8626ed79d451140800e03b59b956f8210e556067407d13dc90fa9e8b872bfb8f";
    const ENCAPS_EK: &str = "400865ed10b619aa5811139bc086825782b2b7124f757c83ae794444bc78a47896acf1262c81351077893bfc56f90449c2fa5f6e586dd37c0b9b581992638cb7e7bcbbb99afe4781d80a50e69463fbd988722c3635423e27466c71dcc674527ccd728968cbcdc00c5c9035bb0af2c9922c7881a41dd2875273925131230f6ca59e9136b39f956c93b3b2d14c641b089e07d0a840c893ecd76bbf92c805456668d07c621491c5c054991a656f511619556eb97782e27a3c785124c70b0daba6c624d18e0f9793f96ba9e1599b17b30dccc0b4f3766a07b23b257309cd76aba072c2b9c9744394c6ab9cb6c54a97b5c57861a58dc0a03519832ee32a07654a070c0c8c4e8648addc355f274fc6b92a087b3f9751923e44274f858c49caba72b65851b3adc48936955097cad9553f5a263f1844b52a020ff7ca89e881a01b95d957a3153c0a5e0a1ccd66b1821a2b8632546e24c7cbbc4cb08808cac37f7da6b16f8aced052cdb2564948f1ab0f768a0d3286ccc7c3749c63c781530fa1ae670542855004a645b522881ec1412bdae342085a9dd5f8126af96bbdb0c1af69a15562cb2a155a100309d1b641d08b2d4ed17bfbf0bc04265f9b10c108f850309504d772811bba8e2be16249aa737d879fc7fb255ee7a6a0a753bd93741c61658ec074f6e002b019345769113cc013ff7494ba8378b11a172260aaa53421bde03a35589d57e322fefa4100a4743926ab7d62258b87b31ccbb5e6b89cb10b271aa05d994bb5708b23ab327ecb93c0f3156869f0883da2064f795e0e2ab7d3c64d61d2303fc3a29e1619923ca801e59fd752ca6e7649d303c9d20788e1214651b06995eb260c929a1344a849b25ca0a01f1eb52913686bba619e23714464031a78439287fca78f4c0476223eea61b7f25a7ce42cca901b2aea129817894ba3470823854f3e5b28d86ba979e54671862d90470b1e7838972a81a48107d6ac0611406b21fbcce1db7702ea9dd6ba6e40527b9dc663f3c93bad056dc28511f66c3e0b928db8879d22c592685cc775a6cd574ac3bce3b27591c821929076358a2200b377365f7efb9e40c3bf0ff0432986ae4bc1a242ce9921aa9e22448819585dea308eb039";
    const ENCAPS_M: &str = "147c03f7a5bebba406c8fae1874d7f13c80efe79a3a9a874cc09fe76f6997615";
    const ENCAPS_CT: &str = "113db2dd06871235e7bc36c9dcaa528fc26ce5db9ecc1dc32e957d7ffb3c7429d50c3c3577a515d3183a1b9d267b936b7eb8f543a3afb77765ca7938f78aa6438ce80a06a6966d0d06af75ba3e0d4f37bac73369f5a729f73e85729edd97c8c2a8cc2619e4cf7b6091869e909fd47d9709149204b0837d8d6f25d267972be63bad34b544523c01c09de3b1fa1d6b7b059eee9e652062fe870f68c68005339ea181e1d0767c152aeb38faf0f9245ae59d5cb0d2b7f201229ed97020d0623a46100d097b0ce1154e028ae6194de05de97dd9ae2e85ffd25d95eb22effe5ba19cd807c530ebaa9fe9f642ccacff47ed15c22bfe3036ebf8ad9c8ed23240aeebaa24d135755100b85ecee3174906e46312062ceecac75de5275256c2c1a653fd6915b1b30c8ecbb6fd4280437453173a96238bc7d108892343e033bcd98e437e789fc5bebaa12b2634b51ed0d589f11143a021d8ecce594fdd48dae84c8063ef3581bc378a48da4e51bb175b0db47f9dcf99318c30225ca7fa79c879bf1c9397b5ccc5efad94c500ed7f9f385d088e34932221fc0fc9afe51f6875548131697695478abdc8736f10095a6b92ec679fe0e2ae5d8b335355d58dae4d4f0b17aa5d1e52f1d45584a892c34ce4b04fcd00981d51caa16064bad92d019dc3aded919684112b29daa28b9dae09b86b21a93310d5fbc6527b224b9ce87d2782bb294673f0ec06f26b087652a18d6ad7b1c93303ef0561c0fc9cd4f678f606f192cf5df92b1548f5dd2687edbeccfc6d4e9de4bd50d3c74fb275abd9b3e90277db4a0069c0a2a7136f50cead4b2f1995faaf168040e9e4beb7c5722049d6da6402992fcea45097df7c1c20fb068222000576935a0806773451921f54c55fbf593a4f147c1fef3acaf0cfa907ae48c8c06312cfdf5186904bec7fed4ed933c9256ab04cbfa03a967c1f7ead4ab40df116be660e27ca2b543526d4b9684c31e1e42383b969f896299d71390cc85b703202acadecfa8c40965c08c53b5671e0d59455bc5a8586c655db8c2ade4ba8877f19b6000e18f8feadda7ede8fe80aa662d694c6d8c33b52";
    const ENCAPS_SS: &str = "319839e82ab6b222de7b619e80da8391522bbb37677018494a4742c53f9abfdf";
    const DECAPS_SEED: &str = "a3896e30892230a6c1dff667f8caee759ff84a08e3462ae484fcbca9971d7959cdc6c5ec65f10a5a24b5145aac863232ee3b2229ca3a6c4b9c8a2dafc315d9d4";
    const DECAPS_CT: &str = "00ec7fcdb617629fead7f43cf59a7d3a0b946b5c5f472407812c15c44249e52974483eb31fb6ce5e15728708ef24f78bb61bb5c8b6ebb4e8a96e5b898e069c499c44a57efb0907234597e810f4de40d85d6eacd775b83400937ac863cfe5d406469b8d3ca4f6dbe0aced60fbecb32588f1ddaaa08ba5c5b177ab51b548d8ae2218eb2d9b02b31cb4bb6e7754b6a74856316ad3e0394025f750412023a74ab851fc03171cada993c6469fa254b5d384edab1efe8f2efb6eba37c7ba7434bb243331938849114ad398cf91038fb96c30a712f47e1c7183956838d487016f023bd9900a94c606edaa42bf0e67f2aedd03f5a581e55af29e24af061ba73da64c3869d7598a0c95c3c8330ecb4481cab2c85ccaaa366f99f3bafc980362f4d701a233d0967ded78e4f1874b42cda774b888d31f1671d6567d1636d5b2bcc117e2a256f343541c3e173e900b6d6c71bcd55479d23dee6b54e2fe32303c7955fa5f567894605ed75e65e54858222c0d065ba9231fcd82ab86af63c242d10d1d30b4176e2bb8169fbd7f03cfa044098853382083284ef8cecf05f9d0bd3d9af84f6df551e3d11e9281794d36a619f61e47901ea0dd695782241250f0b5c2a20d76d3afefcb11d015179d6a9a74121c448e315f507cb29add40da4eb05cae27320c4b18a25d7af24ac7b0bdf7382143d4d02db3e7d016f9ff5638e0df7968f785ac8000c7545a1a70d6fd43cc3ba28d82e9eb6ccb391e094ba85a49ad6e9f8fd8faa9954062a5df13c69847bee485bc6624b40b8128fe911231b4ef9b4a22ced4f8140df65a5b8180665128273fde02955a65921f0d1be139fbe1edf0ac01db1d2a5ffd95d63d33b0a7627cab4bcd37647238c80197d4fa88a7e34d4caa066dba2ae6fefff6a1e804a72d49ed443c29b2db313fdf25d98d0dee992befc4572f8b1eee0db7227b6e202ef69ea8340ae3690fc064d3edfd8d067934db3061767e4857e805e888294efa7248743fcaa1e01acdaf491de408c58869bc9624c951103c079793be1edfa9442df4dece40eabb99e9b01410fc0108b26a13cd424cd9a9de5bafa1fc";
    const DECAPS_SS: &str = "cf3bcfeb2679cb43658fcdcd01aa1505bcea1e72a165ccac7bfb66d9dc0c0e90";

    let seed = hex_decode(KEYGEN_SEED);
    let mut dk = Decapsulation_Key::default();
    assert!(decapsulation_key_set_bytes(
        &mut dk,
        Parameters::ML_KEM_512,
        &seed
    ));
    let mut ek = vec![0u8; ENCAPSULATION_KEY_SIZES[Parameters::ML_KEM_512 as usize]];
    decapsulation_key_encaps_bytes(&dk, &mut ek);
    assert!(ek == hex_decode(KEYGEN_EK), "Wycheproof keygen ek mismatch");

    let mut expanded = vec![0u8; DECAPSULATION_KEY_EXPANDED_SIZES[Parameters::ML_KEM_512 as usize]];
    decapsulation_key_expanded_bytes(&dk, &mut expanded);
    assert!(
        expanded == hex_decode(KEYGEN_EXPANDED_DK),
        "Wycheproof keygen expanded dk mismatch"
    );

    let mut shared = [0u8; SHARED_SECRET_SIZE];
    let mut ct = vec![0u8; CIPHERTEXT_SIZES[Parameters::ML_KEM_512 as usize]];
    let raw_ek = hex_decode(ENCAPS_EK);
    let mut ek_struct = Encapsulation_Key::default();
    assert!(encapsulation_key_set_bytes(
        &mut ek_struct,
        Parameters::ML_KEM_512,
        &raw_ek
    ));
    let m = hex_decode(ENCAPS_M);
    crate::_mlkem::kem_encaps_internal(&mut shared, &mut ct, &ek_struct, &m);
    assert!(ct == hex_decode(ENCAPS_CT), "Wycheproof encaps ct mismatch");
    assert!(
        shared[..] == hex_decode(ENCAPS_SS)[..],
        "Wycheproof encaps shared secret mismatch"
    );

    let dec_seed = hex_decode(DECAPS_SEED);
    let mut dec_dk = Decapsulation_Key::default();
    assert!(decapsulation_key_set_bytes(
        &mut dec_dk,
        Parameters::ML_KEM_512,
        &dec_seed
    ));
    let dec_ct = hex_decode(DECAPS_CT);
    let mut dec_shared = [0u8; SHARED_SECRET_SIZE];
    assert!(decaps(&dec_dk, &dec_ct, &mut dec_shared));
    assert!(
        dec_shared[..] == hex_decode(DECAPS_SS)[..],
        "Wycheproof decaps shared secret mismatch"
    );
    return;
}
