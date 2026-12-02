"""Serve an already-built OCS preview on loopback; never compiles or watches."""
import argparse
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

class PreviewHandler(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cache-Control", "no-store")
        super().end_headers()

    def do_GET(self):
        if self.path == "/":
            self.send_response(302)
            self.send_header("Location", "/app/")
            self.end_headers()
            return
        super().do_GET()

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--root",type=Path,required=True,help="OCS dist directory containing app/")
    p.add_argument("--port",type=int,default=8791)
    args=p.parse_args()
    root=args.root.resolve()
    if not (root/"app/index.html").is_file():
        raise SystemExit("No completed OCS web build found")
    server=ThreadingHTTPServer(("127.0.0.1",args.port),partial(PreviewHandler,directory=str(root)))
    print(f"OCS shared projection preview: http://127.0.0.1:{args.port}/app/",flush=True)
    server.serve_forever()

if __name__=="__main__":main()
