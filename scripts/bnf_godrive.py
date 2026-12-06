#!/usr/bin/env python3
"""Anonymous client for the BnF GoAnywhere public link (GoDrive).

Lists folders and downloads files exactly as the web page does: a JSF form
post per click, with the page's own session and view state. No credentials.
"""
import html, http.cookiejar, re, sys, urllib.parse, urllib.request

BASE = "https://transfert.bnf.fr"
ACTION = BASE + "/webclient/godrive/PublicGoDrive.xhtml"

class GoDrive:
    def __init__(self, link):
        self.jar = http.cookiejar.CookieJar()
        self.op = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(self.jar))
        self.op.addheaders = [("User-Agent", "translationum-bulk-profile (+https://github.com/onerkoray/translationum)")]
        page = self.op.open(link, timeout=60).read().decode()
        self._state(page)
        self.rows = self._rows(page)

    def _state(self, text):
        m = re.search(r'javax\.faces\.ViewState[^>]*value="([^"]+)"', text) or re.search(r'<update id="[^"]*ViewState[^"]*"><!\[CDATA\[(.*?)\]\]>', text)
        if m:
            self.vs = html.unescape(m.group(1))

    @staticmethod
    def _rows(text):
        out = []
        for row in re.findall(r'<tr[^>]*data-ri="\d+"[^>]*>(.*?)</tr>', text, re.S):
            a = re.search(r'<a id="(fileTable:\d+:[^"]+)"[^>]*>([^<]+)</a>', row)
            cells = [html.unescape(re.sub(r"<[^>]+>", "", c)).strip() for c in re.findall(r"<td[^>]*>(.*?)</td>", row, re.S)]
            if a:
                out.append({"id": a.group(1), "name": html.unescape(a.group(2)).strip(), "cells": cells})
        return out

    def _post(self, data, ajax):
        body = urllib.parse.urlencode({"fileList": "fileList", "fileList_SUBMIT": "1", "fileTable_selection": "",
                                       "javax.faces.ViewState": self.vs, **data}).encode()
        req = urllib.request.Request(ACTION, data=body)
        if ajax:
            req.add_header("Faces-Request", "partial/ajax")
            req.add_header("X-Requested-With", "XMLHttpRequest")
        return self.op.open(req, timeout=600)

    def open_folder(self, name):
        row = next(r for r in self.rows if r["name"] == name)
        text = self._post({"javax.faces.partial.ajax": "true", "javax.faces.source": row["id"],
                           "javax.faces.partial.execute": row["id"],
                           "javax.faces.partial.render": "breadcrumbForm fileList toolbarForm messages",
                           row["id"]: row["id"]}, ajax=True).read().decode()
        self._state(text)
        self.rows = self._rows(html.unescape(text) if "<tr" not in text else text)
        return self.rows

    def download(self, name, path):
        row = next(r for r in self.rows if r["name"] == name)
        resp = self._post({row["id"]: row["id"]}, ajax=False)
        ctype = resp.headers.get("Content-Type", "")
        if "html" in ctype:
            raise RuntimeError(f"{name}: got a page, not a file ({ctype})")
        n = 0
        with open(path, "wb") as f:
            while chunk := resp.read(1 << 20):
                f.write(chunk); n += len(chunk)
        return n

if __name__ == "__main__":  # list a folder: bnf_godrive.py LINK [FOLDER ...]
    d = GoDrive(sys.argv[1])
    for folder in sys.argv[2:]:
        d.open_folder(folder)
    for r in d.rows:
        print(r["name"], "|", " | ".join(r["cells"][1:]))
