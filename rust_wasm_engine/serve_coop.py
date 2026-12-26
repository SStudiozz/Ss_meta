#!/usr/bin/env python3
"""Local HTTP server with COOP/COEP headers required for SharedArrayBuffer & WASM threads."""
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
import sys


class CoopCoepHandler(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cross-Origin-Resource-Policy", "same-origin")
        super().end_headers()


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8080
    print(f"Serving with COOP/COEP at http://127.0.0.1:{port}")
    ThreadingHTTPServer(("127.0.0.1", port), CoopCoepHandler).serve_forever()
