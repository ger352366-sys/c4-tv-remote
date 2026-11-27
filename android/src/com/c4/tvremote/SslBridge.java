package com.c4.tvremote;

import java.io.ByteArrayInputStream;
import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.InetSocketAddress;
import java.security.KeyPair;
import java.security.KeyPairGenerator;
import java.security.KeyStore;
import java.security.MessageDigest;
import java.security.PrivateKey;
import java.security.PublicKey;
import java.security.SecureRandom;
import java.security.Signature;
import java.security.cert.Certificate;
import java.security.cert.CertificateFactory;
import java.security.cert.X509Certificate;
import java.security.interfaces.RSAPublicKey;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicLong;
import javax.net.ssl.KeyManagerFactory;
import javax.net.ssl.SSLContext;
import javax.net.ssl.SSLSession;
import javax.net.ssl.SSLSocket;
import javax.net.ssl.SSLSocketFactory;
import javax.net.ssl.TrustManager;
import javax.net.ssl.X509TrustManager;

public class SslBridge {
    private static final String KEY_ALIAS = "c4_atv_v2";
    private static final char[] STORE_PASS = "c4remote".toCharArray();
    private static final AtomicLong NEXT_HANDLE = new AtomicLong(1);
    private static final ConcurrentHashMap<Long, SSLSocket> SOCKETS = new ConcurrentHashMap<Long, SSLSocket>();
    private static SSLContext cachedCtx;
    private static X509Certificate clientCert;
    private static File filesDir;

    public static synchronized void init(File dir) {
        filesDir = dir;
    }

    private static byte[] derTag(int tag, byte[] content) {
        ByteArrayOutputStream out = new ByteArrayOutputStream();
        out.write(tag);
        int len = content.length;
        if (len < 0x80) {
            out.write(len);
        } else if (len <= 0xFF) {
            out.write(0x81);
            out.write(len);
        } else {
            out.write(0x82);
            out.write((len >> 8) & 0xFF);
            out.write(len & 0xFF);
        }
        out.write(content, 0, content.length);
        return out.toByteArray();
    }

    private static byte[] derSeq(byte[]... parts) {
        ByteArrayOutputStream body = new ByteArrayOutputStream();
        for (int i = 0; i < parts.length; i++) {
            body.write(parts[i], 0, parts[i].length);
        }
        return derTag(0x30, body.toByteArray());
    }

    private static X509Certificate createSelfSignedCert(KeyPair kp) throws Exception {
        // SHA256withRSA OID 1.2.840.113549.1.1.11 + NULL
        byte[] algId = new byte[] {
            0x30, 0x0d, 0x06, 0x09, 0x2a, (byte) 0x86, 0x48, (byte) 0x86,
            (byte) 0xf7, 0x0d, 0x01, 0x01, 0x0b, 0x05, 0x00
        };
        byte[] version = derTag(0xA0, derTag(0x02, new byte[] { 0x02 })); // v3
        byte[] serialBytes = new byte[8];
        new SecureRandom().nextBytes(serialBytes);
        serialBytes[0] = (byte) ((serialBytes[0] & 0x7F) | 0x01);
        byte[] serial = derTag(0x02, serialBytes);

        // CN=C4 TV Remote
        byte[] cnVal = "C4 TV Remote".getBytes("UTF-8");
        byte[] cnAttr = derSeq(new byte[] { 0x06, 0x03, 0x55, 0x04, 0x03 }, derTag(0x0C, cnVal));
        byte[] rdn = derTag(0x31, cnAttr);
        byte[] name = derSeq(rdn);

        byte[] tNotBefore = derTag(0x17, "240101000000Z".getBytes("US-ASCII"));
        byte[] tNotAfter = derTag(0x17, "490101000000Z".getBytes("US-ASCII"));
        byte[] validity = derSeq(tNotBefore, tNotAfter);

        byte[] spki = kp.getPublic().getEncoded();
        byte[] tbs = derSeq(version, serial, algId, name, validity, name, spki);

        Signature sig = Signature.getInstance("SHA256withRSA");
        sig.initSign(kp.getPrivate());
        sig.update(tbs);
        byte[] sigBytes = sig.sign();

        ByteArrayOutputStream bitStr = new ByteArrayOutputStream();
        bitStr.write(0x00);
        bitStr.write(sigBytes, 0, sigBytes.length);

        byte[] fullDer = derSeq(tbs, algId, derTag(0x03, bitStr.toByteArray()));
        CertificateFactory cf = CertificateFactory.getInstance("X.509");
        return (X509Certificate) cf.generateCertificate(new ByteArrayInputStream(fullDer));
    }

    private static synchronized SSLContext getSslContext() throws Exception {
        if (cachedCtx != null) return cachedCtx;

        KeyStore ks = KeyStore.getInstance("PKCS12");
        File p12File = filesDir != null ? new File(filesDir, "c4_atv_id.p12") : null;
        boolean loaded = false;
        if (p12File != null && p12File.exists()) {
            try {
                FileInputStream fis = new FileInputStream(p12File);
                ks.load(fis, STORE_PASS);
                fis.close();
                Certificate c = ks.getCertificate(KEY_ALIAS);
                if (c instanceof X509Certificate && ks.getKey(KEY_ALIAS, STORE_PASS) instanceof PrivateKey) {
                    clientCert = (X509Certificate) c;
                    loaded = true;
                }
            } catch (Throwable ignored) {}
        }

        if (!loaded) {
            ks.load(null, STORE_PASS);
            KeyPairGenerator kpg = KeyPairGenerator.getInstance("RSA");
            kpg.initialize(2048, new SecureRandom());
            KeyPair kp = kpg.generateKeyPair();
            clientCert = createSelfSignedCert(kp);
            ks.setKeyEntry(KEY_ALIAS, kp.getPrivate(), STORE_PASS, new Certificate[] { clientCert });
            if (p12File != null) {
                try {
                    FileOutputStream fos = new FileOutputStream(p12File);
                    ks.store(fos, STORE_PASS);
                    fos.close();
                } catch (Throwable ignored) {}
            }
        }

        KeyManagerFactory kmf = KeyManagerFactory.getInstance(KeyManagerFactory.getDefaultAlgorithm());
        kmf.init(ks, STORE_PASS);

        TrustManager[] trustAll = new TrustManager[] {
            new X509TrustManager() {
                public X509Certificate[] getAcceptedIssuers() { return new X509Certificate[0]; }
                public void checkClientTrusted(X509Certificate[] certs, String authType) {}
                public void checkServerTrusted(X509Certificate[] certs, String authType) {}
            }
        };

        SSLContext ctx = SSLContext.getInstance("TLS");
        ctx.init(kmf.getKeyManagers(), trustAll, new SecureRandom());
        cachedCtx = ctx;
        return ctx;
    }

    public static long connect(String host, int port, int timeoutMs) {
        try {
            SSLContext ctx = getSslContext();
            SSLSocketFactory factory = ctx.getSocketFactory();
            SSLSocket sock = (SSLSocket) factory.createSocket();
            sock.connect(new InetSocketAddress(host, port), timeoutMs);
            sock.setSoTimeout(2500);
            sock.setTcpNoDelay(true);
            sock.startHandshake();
            long id = NEXT_HANDLE.getAndIncrement();
            SOCKETS.put(id, sock);
            return id;
        } catch (Throwable t) {
            return -1L;
        }
    }

    public static boolean write(long handle, byte[] data) {
        SSLSocket s = SOCKETS.get(handle);
        if (s == null) return false;
        try {
            OutputStream os = s.getOutputStream();
            os.write(data);
            os.flush();
            return true;
        } catch (Throwable t) {
            return false;
        }
    }

    public static int read(long handle, byte[] buf) {
        SSLSocket s = SOCKETS.get(handle);
        if (s == null) return -1;
        try {
            InputStream is = s.getInputStream();
            int n = is.read(buf);
            return n < 0 ? -1 : n;
        } catch (Throwable t) {
            return -1;
        }
    }

    public static void setTimeout(long handle, int ms) {
        SSLSocket s = SOCKETS.get(handle);
        if (s != null) {
            try { s.setSoTimeout(ms); } catch (Throwable ignored) {}
        }
    }

    public static void close(long handle) {
        SSLSocket s = SOCKETS.remove(handle);
        if (s != null) {
            try { s.close(); } catch (Throwable ignored) {}
        }
    }

    private static byte[] stripLeadingZero(byte[] b) {
        int i = 0;
        while (i < b.length - 1 && b[i] == 0) i++;
        if (i == 0) return b;
        byte[] out = new byte[b.length - i];
        System.arraycopy(b, i, out, 0, out.length);
        return out;
    }

    public static byte[] computeAtvSecret(long handle, String pinHex) {
        SSLSocket s = SOCKETS.get(handle);
        if (s == null || pinHex == null || clientCert == null) return null;
        try {
            String clean = pinHex.trim().replace(" ", "").toUpperCase(java.util.Locale.US);
            if (clean.length() < 4 || (clean.length() % 2) != 0) return null;

            SSLSession session = s.getSession();
            Certificate[] peerCerts = session.getPeerCertificates();
            if (peerCerts == null || peerCerts.length == 0) return null;
            PublicKey serverPk = peerCerts[0].getPublicKey();
            if (!(serverPk instanceof RSAPublicKey)) return null;
            if (!(clientCert.getPublicKey() instanceof RSAPublicKey)) return null;

            RSAPublicKey cRsa = (RSAPublicKey) clientCert.getPublicKey();
            RSAPublicKey sRsa = (RSAPublicKey) serverPk;

            MessageDigest md = MessageDigest.getInstance("SHA-256");
            md.update(stripLeadingZero(cRsa.getModulus().toByteArray()));
            md.update(stripLeadingZero(cRsa.getPublicExponent().toByteArray()));
            md.update(stripLeadingZero(sRsa.getModulus().toByteArray()));
            md.update(stripLeadingZero(sRsa.getPublicExponent().toByteArray()));

            int nonceStart = clean.length() >= 6 ? 2 : 0;
            byte[] nonce = new byte[(clean.length() - nonceStart) / 2];
            for (int i = 0; i < nonce.length; i++) {
                int idx = nonceStart + i * 2;
                nonce[i] = (byte) Integer.parseInt(clean.substring(idx, idx + 2), 16);
            }
            md.update(nonce);
            byte[] digest = md.digest();

            if (clean.length() >= 6) {
                byte check = (byte) Integer.parseInt(clean.substring(0, 2), 16);
                if (digest[0] != check) {
                    return null;
                }
            }
            return digest;
        } catch (Throwable t) {
            return null;
        }
    }
}
