package app.aerimusic.android;

import android.security.keystore.KeyGenParameterSpec;
import android.security.keystore.KeyProperties;
import android.util.Base64;
import java.security.KeyStore;
import java.util.Arrays;
import javax.crypto.Cipher;
import javax.crypto.KeyGenerator;
import javax.crypto.SecretKey;
import javax.crypto.spec.GCMParameterSpec;

// The original vault atomically replaces the encrypted file. Only this
// installation's Keystore holds the key, and Android backup is disabled.
final class Vault {
    private static final String ALIAS = "AeriSessions";

    private static synchronized SecretKey key(boolean create) throws Exception {
        KeyStore store = KeyStore.getInstance("AndroidKeyStore");
        store.load(null);
        if (!create || store.containsAlias(ALIAS)) return (SecretKey)store.getKey(ALIAS, null);
        KeyGenerator generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore");
        generator.init(new KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT | KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).build());
        return generator.generateKey();
    }

    static String protect(String value, boolean encrypt) throws Exception {
        byte[] input = Base64.decode(value, Base64.NO_WRAP);
        Cipher cipher = Cipher.getInstance("AES/GCM/NoPadding");
        byte[] result;
        if (encrypt) {
            cipher.init(Cipher.ENCRYPT_MODE, key(true));
            byte[] nonce = cipher.getIV();
            if (nonce.length != 12) throw new IllegalStateException();
            byte[] sealed = cipher.doFinal(input);
            result = Arrays.copyOf(nonce, nonce.length + sealed.length);
            System.arraycopy(sealed, 0, result, nonce.length, sealed.length);
        } else {
            cipher.init(Cipher.DECRYPT_MODE, key(false), new GCMParameterSpec(128, input, 0, 12));
            result = cipher.doFinal(input, 12, input.length - 12);
        }
        return Base64.encodeToString(result, Base64.NO_WRAP);
    }
}
