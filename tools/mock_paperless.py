#!/usr/bin/env python3
"""A tiny Paperless-ngx imitation for manual tests of the upload.

    python3 tools/mock_paperless.py [port]      (token: "secret")

Supports the endpoints Sortex uses. Documents with a title that was already
uploaded are reported as duplicates. Tasks finish after ~2 seconds.
"""
import json
import re
import sys
import time
import uuid
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlparse

TAGS = {}       # id -> name
DOCS = {}       # id -> {"title", "tags", "created"}
TASKS = {}      # uuid -> (created_at, result dict)


class H(BaseHTTPRequestHandler):
    def log_message(self, *a):
        pass

    def send(self, code, obj):
        body = json.dumps(obj).encode()
        self.send_response(code)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def auth(self):
        if self.headers.get("Authorization") != "Token secret":
            self.send(401, {"detail": "Ungültiges Token."})
            return False
        return True

    def body(self):
        n = int(self.headers.get("Content-Length", 0))
        return self.rfile.read(n)

    def do_GET(self):
        if not self.auth():
            return
        u = urlparse(self.path)
        q = parse_qs(u.query)
        if u.path == "/api/tags/":
            res = [{"id": i, "name": n} for i, n in sorted(TAGS.items())]
            return self.send(200, {"count": len(res), "next": None, "results": res})
        if u.path == "/api/tasks/":
            tid = q.get("task_id", [""])[0]
            created, result = TASKS.get(tid, (0, None))
            if result is None:
                return self.send(200, [])
            if time.time() - created < 2:
                return self.send(200, [{"task_id": tid, "status": "STARTED", "result": None}])
            return self.send(200, [dict(task_id=tid, **result)])
        if u.path == "/api/documents/":
            tag = int(q.get("tags__id__all", ["0"])[0])
            res = [{"id": i} for i, d in DOCS.items() if tag in d["tags"]]
            return self.send(200, {"count": len(res), "next": None, "results": res})
        self.send(404, {})

    def do_POST(self):
        if not self.auth():
            return
        u = urlparse(self.path)
        data = self.body()
        if u.path == "/api/tags/":
            v = json.loads(data)
            assert v.get("matching_algorithm") == 0, "Sortex must disable auto matching"
            i = max(TAGS, default=0) + 1
            TAGS[i] = v["name"]
            return self.send(201, {"id": i, "name": v["name"]})
        if u.path == "/api/documents/post_document/":
            text = data.decode("latin-1")
            field = lambda n: re.findall(r'name="%s"\r\n\r\n([^\r]*)' % n, text)
            title = field("title")[0].encode("latin-1").decode("utf-8")
            tags = [int(t) for t in field("tags")]
            tid = str(uuid.uuid4())
            if any(d["title"] == title for d in DOCS.values()):
                TASKS[tid] = (time.time(), {"status": "FAILURE", "result": f"{title}: Not consuming {title}: It is a duplicate of {title} (#1)"})
            else:
                i = max(DOCS, default=0) + 1
                DOCS[i] = {"title": title, "tags": tags, "created": field("created")[0]}
                TASKS[tid] = (time.time(), {"status": "SUCCESS", "result": "Success", "related_document": str(i)})
                print(f"+ #{i} {title}  created={field('created')[0]}  tags={[TAGS[t] for t in tags]}", flush=True)
            return self.send(200, tid)
        if u.path == "/api/documents/bulk_edit/":
            v = json.loads(data)
            for i in v["documents"]:
                DOCS.pop(i, None)
            print(f"- deleted {v['documents']}", flush=True)
            return self.send(200, {"result": "OK"})
        self.send(404, {})

    def do_DELETE(self):
        if not self.auth():
            return
        m = re.match(r"/api/tags/(\d+)/", self.path)
        if m:
            TAGS.pop(int(m.group(1)), None)
            self.send_response(204)
            self.end_headers()
            return
        self.send(404, {})


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8765
    for name in ["Versicherung", "Steuer", "Rechnung"]:
        TAGS[len(TAGS) + 1] = name
    print(f"Mock Paperless on http://127.0.0.1:{port}", flush=True)
    ThreadingHTTPServer(("127.0.0.1", port), H).serve_forever()
