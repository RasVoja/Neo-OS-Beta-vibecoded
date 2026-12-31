#!/usr/bin/env python3
"""A radio station and a station directory for the boot test (step 1346).

  radio-test-server.py <file.mp3> <port>

Serves this computer only: /csv/stations/search the directory (Serbian names,
one line far too long), /live the MP3 with ICY titles in real time, /moved
a redirect to it, /list a playlist, /secure a redirect to https, /aac
another kind of sound, /short a station that stops after a second.
"""
import http.server
import sys
import time

music = open(sys.argv[1], "rb").read()
port = int(sys.argv[2])
METAINT = 8192
HERE = "http://10.0.2.2:%d" % port


class Station(http.server.BaseHTTPRequestHandler):
    def answer(self, code, head, body=b""):
        self.send_response(code)
        for k, v in head.items():
            self.send_header(k, v)
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        path = self.path.split("?")[0]
        print("asked", self.path, flush=True)
        if path == "/csv/stations/search":
            rows = ["changeuuid,name,url,url_resolved,homepage,codec,bitrate"]
            rows.append('1,"Radio Proba, Beograd",http://x,%s/moved,,MP3,128' % HERE)
            rows.append("2,Predugačka,http://x,http://y/%s,,MP3,128" % ("z" * 20000))
            rows.append("3,Čačak uživo,http://x,%s/list,,MP3,128" % HERE)
            rows.append("4,Sigurna,http://x,https://secure/,,MP3,128")
            return self.answer(200, {"Content-Type": "text/csv"}, ("\r\n".join(rows) + "\r\n").encode())
        if path == "/moved":
            return self.answer(302, {"Location": HERE + "/live"})
        if path == "/secure":
            return self.answer(302, {"Location": "https://10.0.2.2/live"})
        if path == "/list":
            return self.answer(200, {"Content-Type": "audio/x-mpegurl"}, ("#EXTM3U\n%s/live\n" % HERE).encode())
        if path == "/aac":
            return self.answer(200, {"Content-Type": "audio/aacp"}, b"x" * 100)
        if path not in ("/live", "/short"):
            return self.answer(404, {})
        self.send_response(200)
        for k, v in {"Content-Type": "audio/mpeg", "icy-name": "Radio Proba", "icy-metaint": METAINT}.items():
            self.send_header(k, v)
        self.end_headers()
        sent, start, song, at = 0, time.time(), 0, 0
        try:
            while path == "/live" or sent < 24000:
                piece = (music[at:] + music)[:METAINT]
                at = (at + METAINT) % len(music)
                title = b""
                if song % 6 == 0:
                    title = ("StreamTitle='Proba – pesma %d čšž';" % (song // 6 + 1)).encode()
                song += 1
                title += bytes(-len(title) % 16)
                self.wfile.write(piece + bytes([len(title) // 16]) + title)
                sent += METAINT
                # 192 kbit/s after the first three seconds of sound.
                ahead = sent / 24000 - 3 - (time.time() - start)
                if ahead > 0:
                    time.sleep(ahead)
        except OSError:
            print("listener left", flush=True)

    def log_message(self, *a):
        pass


http.server.ThreadingHTTPServer(("127.0.0.1", port), Station).serve_forever()
