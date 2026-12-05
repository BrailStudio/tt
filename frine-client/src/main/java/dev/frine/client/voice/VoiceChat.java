package dev.frine.client.voice;

import dev.frine.client.Settings;
import net.minecraft.client.Minecraft;
import net.minecraft.world.entity.player.Player;
import org.concentus.OpusApplication;
import org.concentus.OpusDecoder;
import org.concentus.OpusEncoder;
import org.concentus.OpusException;
import org.concentus.OpusSignal;

import javax.sound.sampled.AudioFormat;
import javax.sound.sampled.AudioSystem;
import javax.sound.sampled.DataLine;
import javax.sound.sampled.SourceDataLine;
import javax.sound.sampled.TargetDataLine;
import java.net.DatagramPacket;
import java.net.DatagramSocket;
import java.net.InetAddress;
import java.net.InetSocketAddress;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

/**
 * Proximity voice chat. The microphone is encoded with Opus and sent over UDP to a relay that
 * Frine's owner runs (frine-voice-relay). Only players on the same server, in the same dimension
 * and within range are forwarded to each other.
 *
 * Packet layout (big endian), same in both directions:
 *   0-1 "FV"  2 type (1 audio, 2 hello/keepalive, 3 bye)  3-10 room  11-26 uuid  27-28 seq
 *   29-40 x,y,z (float)  41-44 dimension (int)  45.. opus payload
 *
 * Not encrypted and players are not verified: use it with people and servers you trust.
 */
public final class VoiceChat {
    private static final VoiceChat INSTANCE = new VoiceChat();
    public static VoiceChat get() { return INSTANCE; }

    static final int RATE = 16000, FRAME = 320, HEADER = 45;
    static final double MAX_RANGE = 48, FULL_VOLUME = 8;
    private static final AudioFormat FORMAT = new AudioFormat(RATE, 16, 1, true, false);

    private static final class Speaker {
        OpusDecoder dec;
        final ArrayDeque<short[]> queue = new ArrayDeque<>();
        volatile double x, y, z;
        volatile int dim;
        volatile long lastHeard;
        int lastSeq = -1;
    }

    private final Map<UUID, Speaker> speakers = new ConcurrentHashMap<>();

    // local state, written from the game thread, read from audio threads
    private volatile boolean pttDown;
    private volatile double px, py, pz;
    private volatile int dim;
    private volatile UUID self;

    private volatile boolean running;
    private volatile String state = "off";
    private volatile boolean talking;
    private DatagramSocket socket;
    private InetSocketAddress relay;
    private byte[] room = new byte[8];
    private Thread capture, receive, playback;

    public static String configuredRelay() {
        String p = System.getProperty("frine.voice.relay");
        return (p != null && !p.isBlank()) ? p.trim() : Settings.voice().relay.trim();
    }

    // ---------- game thread ----------
    public void update(Minecraft mc, boolean ptt) {
        pttDown = ptt;
        Player p = mc.player;
        if (p == null) return;
        self = p.getUUID();
        px = p.getX();
        py = p.getY();
        pz = p.getZ();
        dim = mc.level == null ? 0 : mc.level.dimension().hashCode();
    }

    public synchronized void start(Minecraft mc) {
        stop();
        if (!Settings.voice().enabled || mc.getCurrentServer() == null) return;
        String addr = configuredRelay();
        if (addr.isEmpty() || !addr.contains(":")) {
            state = "no relay set";
            return;
        }
        try {
            int i = addr.lastIndexOf(':');
            relay = new InetSocketAddress(InetAddress.getByName(addr.substring(0, i)), Integer.parseInt(addr.substring(i + 1)));
            room = roomOf(mc.getCurrentServer().ip);
            socket = new DatagramSocket();
            socket.setSoTimeout(500);
        } catch (Exception e) {
            state = "bad relay address";
            return;
        }
        running = true;
        state = "connecting";
        capture = daemon("frine-voice-capture", this::captureLoop);
        receive = daemon("frine-voice-receive", this::receiveLoop);
        playback = daemon("frine-voice-playback", this::playbackLoop);
    }

    public synchronized void stop() {
        if (running && socket != null && relay != null && self != null) {
            try { send(3, new byte[0], 0); } catch (Exception ignored) { }
        }
        running = false;
        talking = false;
        if (socket != null) socket.close();
        socket = null;
        speakers.clear();
        state = "off";
    }

    private static Thread daemon(String name, Runnable r) {
        Thread t = new Thread(r, name);
        t.setDaemon(true);
        t.start();
        return t;
    }

    private static byte[] roomOf(String server) throws Exception {
        byte[] h = MessageDigest.getInstance("SHA-256").digest(server.toLowerCase().getBytes(StandardCharsets.UTF_8));
        byte[] r = new byte[8];
        System.arraycopy(h, 0, r, 0, 8);
        return r;
    }

    // ---------- status for the HUD and menu ----------
    public String statusLine() {
        var v = Settings.voice();
        if (!v.enabled) return "Voice: off";
        if (!running) return "Voice: " + state;
        if (v.muted) return "Voice: muted";
        if (v.deafened) return "Voice: deafened";
        if (talking) return "Voice: talking";
        return v.mode == 0 ? "Voice: ready (hold V)" : "Voice: open mic";
    }

    public List<String> speakingNames(Minecraft mc) {
        List<String> out = new ArrayList<>();
        long now = System.currentTimeMillis();
        for (var e : speakers.entrySet()) {
            if (now - e.getValue().lastHeard > 400) continue;
            Player p = mc.level == null ? null : mc.level.getPlayerByUUID(e.getKey());
            out.add(p == null ? "Someone" : p.getName().getString());
        }
        return out;
    }

    public boolean isRunning() { return running; }

    // ---------- network ----------
    private int seq;

    private void send(int type, byte[] opus, int len) throws Exception {
        ByteBuffer b = ByteBuffer.allocate(HEADER + len);
        b.put((byte) 'F').put((byte) 'V').put((byte) type).put(room);
        b.putLong(self.getMostSignificantBits()).putLong(self.getLeastSignificantBits());
        b.putShort((short) seq++);
        b.putFloat((float) px).putFloat((float) py).putFloat((float) pz).putInt(dim);
        b.put(opus, 0, len);
        byte[] arr = b.array();
        socket.send(new DatagramPacket(arr, arr.length, relay));
    }

    private void receiveLoop() {
        byte[] buf = new byte[2048];
        while (running) {
            try {
                DatagramPacket pkt = new DatagramPacket(buf, buf.length);
                socket.receive(pkt);
                if (pkt.getLength() <= HEADER || buf[0] != 'F' || buf[1] != 'V' || buf[2] != 1) continue;
                ByteBuffer b = ByteBuffer.wrap(buf, 11, pkt.getLength() - 11);
                UUID id = new UUID(b.getLong(), b.getLong());
                if (id.equals(self)) continue;
                int sq = b.getShort() & 0xFFFF;
                Speaker sp = speakers.computeIfAbsent(id, k -> new Speaker());
                sp.x = b.getFloat();
                sp.y = b.getFloat();
                sp.z = b.getFloat();
                sp.dim = b.getInt();
                int len = pkt.getLength() - HEADER;
                if (sp.dec == null) sp.dec = new OpusDecoder(RATE, 1);
                short[] pcm = new short[FRAME];
                sp.dec.decode(buf, HEADER, len, pcm, 0, FRAME, false);
                sp.lastHeard = System.currentTimeMillis();
                sp.lastSeq = sq;
                synchronized (sp.queue) {
                    if (sp.queue.size() > 12) sp.queue.pollFirst();
                    sp.queue.addLast(pcm);
                }
                state = "connected";
            } catch (java.net.SocketTimeoutException ignored) {
                // keep looping so we notice running == false
            } catch (OpusException e) {
                // one bad packet: skip it
            } catch (Exception e) {
                if (running) state = "network error";
            }
        }
    }

    // ---------- microphone ----------
    private void captureLoop() {
        TargetDataLine mic = null;
        try {
            OpusEncoder enc = new OpusEncoder(RATE, 1, OpusApplication.OPUS_APPLICATION_VOIP);
            enc.setBitrate(24000);
            enc.setSignalType(OpusSignal.OPUS_SIGNAL_VOICE);
            mic = (TargetDataLine) AudioSystem.getLine(new DataLine.Info(TargetDataLine.class, FORMAT));
            mic.open(FORMAT, FRAME * 2 * 8);
            mic.start();

            byte[] raw = new byte[FRAME * 2];
            short[] pcm = new short[FRAME];
            byte[] out = new byte[400];
            long lastHello = 0;
            int hang = 0;
            while (running) {
                int n = 0;
                while (n < raw.length && running) n += mic.read(raw, n, raw.length - n);
                if (!running || self == null) continue;

                var v = Settings.voice();
                double sum = 0;
                for (int i = 0; i < FRAME; i++) {
                    int s = (short) ((raw[2 * i] & 0xFF) | (raw[2 * i + 1] << 8));
                    s = (int) Math.max(-32768, Math.min(32767, s * v.mic));
                    pcm[i] = (short) s;
                    sum += (double) s * s;
                }
                double rms = Math.sqrt(sum / FRAME);

                boolean wants;
                if (v.muted || v.deafened) wants = false;
                else if (v.mode == 0) wants = pttDown;
                else {
                    if (rms > 600) hang = 8;
                    wants = hang-- > 0;
                }
                talking = wants;

                long now = System.currentTimeMillis();
                try {
                    if (wants) {
                        int len = enc.encode(pcm, 0, FRAME, out, 0, out.length);
                        send(1, out, len);
                        lastHello = now;
                    } else if (now - lastHello > 1000) {
                        send(2, new byte[0], 0);   // keepalive and position update
                        lastHello = now;
                    }
                } catch (Exception e) {
                    if (running) state = "network error";
                }
            }
        } catch (Exception e) {
            state = "microphone unavailable";
            running = false;
        } finally {
            if (mic != null) { mic.stop(); mic.close(); }
        }
    }

    // ---------- speakers ----------
    private void playbackLoop() {
        SourceDataLine out = null;
        try {
            out = (SourceDataLine) AudioSystem.getLine(new DataLine.Info(SourceDataLine.class, FORMAT));
            out.open(FORMAT, FRAME * 2 * 10);
            out.start();
            int[] mix = new int[FRAME];
            byte[] bytes = new byte[FRAME * 2];
            while (running) {
                var v = Settings.voice();
                java.util.Arrays.fill(mix, 0);
                boolean any = false;
                long now = System.currentTimeMillis();
                for (Speaker sp : speakers.values()) {
                    short[] pcm;
                    synchronized (sp.queue) {
                        // small jitter buffer: wait for 2 frames before starting
                        pcm = (sp.queue.size() >= 2 || (now - sp.lastHeard < 100 && !sp.queue.isEmpty())) ? sp.queue.pollFirst() : null;
                    }
                    if (pcm == null || sp.dim != dim || v.deafened) continue;
                    double dx = sp.x - px, dy = sp.y - py, dz = sp.z - pz;
                    double d = Math.sqrt(dx * dx + dy * dy + dz * dz);
                    if (d > MAX_RANGE) continue;
                    double g = d <= FULL_VOLUME ? 1 : Math.pow(1 - (d - FULL_VOLUME) / (MAX_RANGE - FULL_VOLUME), 2);
                    g *= v.out;
                    for (int i = 0; i < FRAME; i++) mix[i] += (int) (pcm[i] * g);
                    any = true;
                }
                if (!any) {
                    try { Thread.sleep(10); } catch (InterruptedException e) { return; }
                    continue;
                }
                for (int i = 0; i < FRAME; i++) {
                    int s = Math.max(-32768, Math.min(32767, mix[i]));
                    bytes[2 * i] = (byte) s;
                    bytes[2 * i + 1] = (byte) (s >> 8);
                }
                out.write(bytes, 0, bytes.length);   // blocks, which paces this loop
            }
        } catch (Exception e) {
            state = "speakers unavailable";
        } finally {
            if (out != null) { out.stop(); out.close(); }
        }
    }
}
