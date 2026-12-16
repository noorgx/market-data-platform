"""Writes docs/diagrams/architecture.drawio (9 pages). Run: python scripts/generate_diagrams.py
Export: draw.io -x -f png -p <page, from 1> -o docs/diagrams/<n>.png docs/diagrams/architecture.drawio
"""

import pathlib
from xml.sax.saxutils import escape

OUT = pathlib.Path(__file__).resolve().parent.parent / "docs" / "diagrams" / "architecture.drawio"

# One color meaning on every page
OURS = "#1971C2"  # built in this repo
EXT = "#E8590C"  # outside systems and people's tools
DATA = "#2B8A3E"  # data stores, queues, caches
INFRA = "#495057"  # hosting, CI, network
RED = "#C92A2A"  # failure path
GREY = "#868E96"
FILL = {OURS: "#E7F5FF", EXT: "#FFF4E6", DATA: "#EBFBEE", INFRA: "#F1F3F5", RED: "#FFF5F5"}

# AWS architecture icon colors (official categories)
AWS_COMPUTE = "#ED7100"
AWS_DB = "#C925D1"
AWS_STORAGE = "#7AA116"
AWS_NET = "#8C4FFF"
AWS_SEC = "#DD344C"
AWS_MGMT = "#E7157B"
AWS_APP = "#E7157B"


class Page:
    def __init__(self, key, name, w=1500, h=900):
        self.key, self.name, self.w, self.h = key, name, w, h
        self.cells, self.n = [], 1

    def id(self):
        self.n += 1
        return f"{self.key}{self.n}"

    def add(self, style, value="", x=0, y=0, w=120, h=60, parent="1", edge=False, src=None, tgt=None, points=None):
        cid = self.id()
        a = f'id="{cid}" value="{escape(value, {chr(34): "&quot;"})}" style="{style}" parent="{parent}"'
        if edge:
            a += ' edge="1"' + (f' source="{src}"' if src else "") + (f' target="{tgt}"' if tgt else "")
            pts = ""
            if points:
                pts = '<Array as="points">' + "".join(f'<mxPoint x="{px}" y="{py}"/>' for px, py in points) + "</Array>"
            geo = f'<mxGeometry relative="1" as="geometry">{pts}</mxGeometry>'
        else:
            a += ' vertex="1"'
            geo = f'<mxGeometry x="{x}" y="{y}" width="{w}" height="{h}" as="geometry"/>'
        self.cells.append(f"<mxCell {a}>{geo}</mxCell>")
        return cid

    def title(self, text, sub=""):
        self.add("text;html=1;fontSize=20;fontStyle=1;align=left;verticalAlign=middle;", text, 40, 16, 1000, 32)
        if sub:
            self.add("text;html=1;fontSize=12;fontColor=#495057;align=left;verticalAlign=middle;", sub, 40, 46, 1300, 22)

    def box(self, label, x, y, w, h, color, bold=False, size=12):
        return self.add(
            f"rounded=1;arcSize=8;html=1;whiteSpace=wrap;fillColor={FILL.get(color, '#FFFFFF')};strokeColor={color};"
            f"strokeWidth=1.5;fontSize={size};{'fontStyle=1;' if bold else ''}",
            label,
            x,
            y,
            w,
            h,
        )

    def db(self, label, x, y, w=120, h=74, color=DATA):
        return self.add(
            f"shape=cylinder3;boundedLbl=1;backgroundOutline=1;size=10;html=1;whiteSpace=wrap;fillColor={FILL[color]};"
            f"strokeColor={color};strokeWidth=1.5;fontSize=11;",
            label,
            x,
            y,
            w,
            h,
        )

    def queue(self, label, x, y, w=150, h=48):
        return self.add(
            f"shape=mxgraph.basic.layered_rect;dx=8;html=1;whiteSpace=wrap;fillColor={FILL[DATA]};strokeColor={DATA};"
            "strokeWidth=1.5;fontSize=11;",
            label,
            x,
            y,
            w,
            h,
        )

    def redis(self, label, x, y, size=54):
        # Official Redis logo shape from the draw.io "mscae" / "cisco" set is not stable; use the AWS ElastiCache icon.
        return self.aws("elasticache_for_redis", label, x, y, AWS_DB, size)

    def group(self, label, x, y, w, h, color, dashed=True):
        return self.add(
            f"rounded=1;arcSize=3;html=1;fillColor=none;{'dashed=1;' if dashed else ''}strokeColor={color};strokeWidth=2;"
            f"verticalAlign=top;align=left;spacingLeft=10;spacingTop=4;fontStyle=1;fontColor={color};fontSize=12;",
            label,
            x,
            y,
            w,
            h,
        )

    def aws_group(self, kind, label, x, y, w, h, stroke, dashed=False):
        icons = {
            "cloud": "group_aws_cloud_alt",
            "region": "group_region",
            "vpc": "group_vpc2",
            "public": "group_security_group",
            "private": "group_security_group",
            "az": None,
        }
        icon = icons.get(kind)
        style = (
            f"points=[];outlineConnect=0;html=1;whiteSpace=wrap;fontSize=12;fontStyle=1;container=1;collapsible=0;"
            f"recursiveResize=0;shape=mxgraph.aws4.group;grIcon=mxgraph.aws4.{icon};strokeColor={stroke};fillColor=none;"
            f"verticalAlign=top;align=left;spacingLeft=30;fontColor={stroke};{'dashed=1;' if dashed else 'dashed=0;'}"
            if icon
            else f"rounded=0;html=1;fillColor=none;dashed=1;strokeColor={stroke};verticalAlign=top;align=center;fontColor={stroke};fontSize=12;fontStyle=1;"
        )
        return self.add(style, label, x, y, w, h)

    def aws(self, res, label, x, y, color, size=54):
        return self.add(
            f"sketch=0;outlineConnect=0;fontColor=#232F3E;gradientColor=none;fillColor={color};strokeColor=#ffffff;dashed=0;"
            f"verticalLabelPosition=bottom;verticalAlign=top;align=center;html=1;fontSize=11;fontStyle=0;aspect=fixed;"
            f"shape=mxgraph.aws4.resourceIcon;resIcon=mxgraph.aws4.{res};labelBackgroundColor=#FFFFFF;",
            label,
            x,
            y,
            size,
            size,
        )

    def person(self, label, x, y):
        return self.add(
            "shape=umlActor;verticalLabelPosition=bottom;verticalAlign=top;html=1;outlineConnect=0;fontSize=12;"
            "strokeColor=#343A40;fillColor=#FFFFFF;",
            label,
            x,
            y,
            30,
            56,
        )

    def arrow(self, s, t, label="", color=GREY, dashed=False, points=None, both=False):
        return self.add(
            f"edgeStyle=orthogonalEdgeStyle;rounded=1;html=1;endArrow=block;endFill=1;strokeColor={color};strokeWidth=1.5;"
            f"fontSize=10;labelBackgroundColor=#FFFFFF;{'dashed=1;' if dashed else ''}{'startArrow=block;startFill=1;' if both else ''}",
            label,
            edge=True,
            src=s,
            tgt=t,
            points=points,
        )

    def line(self, s, t, label=""):
        return self.add(
            f"endArrow=none;html=1;strokeColor={GREY};fontSize=10;labelBackgroundColor=#FFFFFF;", label, edge=True, src=s, tgt=t
        )

    def text(self, label, x, y, w=300, h=24, size=11, bold=False, color="#212529", align="left"):
        return self.add(
            f"text;html=1;whiteSpace=wrap;align={align};verticalAlign=middle;fontSize={size};fontColor={color};"
            f"{'fontStyle=1;' if bold else ''}",
            label,
            x,
            y,
            w,
            h,
        )

    def legend(self, x, y):
        self.text("Legend", x, y, 120, 20, 12, True)
        for i, (c, t) in enumerate(
            [
                (OURS, "Built in this repo"),
                (EXT, "Outside system / user tool"),
                (DATA, "Data store / queue / cache"),
                (INFRA, "Hosting / CI / network"),
                (RED, "Failure path"),
            ]
        ):
            self.add(f"rounded=1;html=1;fillColor={FILL[c]};strokeColor={c};strokeWidth=1.5;", "", x, y + 26 + i * 22, 16, 14)
            self.text(t, x + 24, y + 21 + i * 22, 190, 22, 11)

    def table(self, title, fields, x, y, color=DATA, w=240):
        h = 26 + 16 * len(fields)
        cid = self.add(
            f"swimlane;fontStyle=1;startSize=26;fillColor={FILL.get(color, '#fff')};strokeColor={color};html=1;fontSize=12;",
            title,
            x,
            y,
            w,
            h,
        )
        self.add(
            "text;html=1;align=left;verticalAlign=top;spacingLeft=6;fontSize=10;whiteSpace=wrap;",
            "<br>".join(fields),
            0,
            26,
            w,
            h - 26,
            parent=cid,
        )
        return cid

    def az(self, path, label, x, y, size=50):
        return self.add(
            f"image;aspect=fixed;html=1;points=[];align=center;fontSize=11;image=img/lib/azure2/{path}.svg;"
            "verticalLabelPosition=bottom;verticalAlign=top;labelBackgroundColor=#FFFFFF;",
            label,
            x,
            y,
            size,
            size,
        )

    def phone(self, label, x, y, color=OURS):
        return self.add(
            f"shape=mxgraph.android.phone2;strokeWidth=2;html=1;fillColor={FILL[color]};strokeColor={color};"
            "verticalLabelPosition=bottom;verticalAlign=top;fontSize=11;whiteSpace=wrap;",
            label,
            x,
            y,
            50,
            90,
        )

    def state(self, label, x, y, color=OURS, w=150, h=50):
        return self.add(
            f"rounded=1;arcSize=30;html=1;whiteSpace=wrap;fillColor={FILL[color]};strokeColor={color};fontSize=11;",
            label,
            x,
            y,
            w,
            h,
        )

    def dot(self, x, y):
        return self.add("ellipse;html=1;fillColor=#212529;strokeColor=none;", "", x, y, 20, 20)

    def xml(self):
        edges = [c for c in self.cells if 'edge="1"' in c]
        others = [c for c in self.cells if 'edge="1"' not in c]
        body = '<mxCell id="0"/><mxCell id="1" parent="0"/>' + "".join(edges + others)
        return (
            f'<diagram id="{self.key}" name="{escape(self.name)}"><mxGraphModel dx="{self.w}" dy="{self.h}" grid="1" gridSize="10" '
            f'guides="1" tooltips="1" connect="1" arrows="1" fold="1" page="1" pageScale="1" pageWidth="{self.w}" '
            f'pageHeight="{self.h}" math="0" shadow="0"><root>{body}</root></mxGraphModel></diagram>'
        )


pages = []


def msg(p, xs, a, b, label, y, color="#212529"):
    p.add(
        f"endArrow=block;endFill=1;html=1;strokeColor={color};fontSize=10;labelBackgroundColor=none;verticalAlign=bottom;fontColor={color};",
        label,
        edge=True,
    )
    p.cells[-1] = p.cells[-1].replace(
        '<mxGeometry relative="1" as="geometry"></mxGeometry>',
        f'<mxGeometry relative="1" as="geometry"><mxPoint x="{xs[a]}" y="{y}" as="sourcePoint"/><mxPoint x="{xs[b]}" y="{y}" as="targetPoint"/></mxGeometry>',
    )


def lifelines(p, cols, top=90, gap=270, x0=60, height=780):
    xs = []
    for i, (n, c) in enumerate(cols):
        x = x0 + i * gap
        xs.append(x + 90)
        p.box(f"<b>{n}</b>", x, top, 180, 40, c)
        p.add(f"line;strokeWidth=1;direction=south;html=1;dashed=1;strokeColor={GREY};", "", x + 89, top + 40, 2, height)
    return xs


GCP = "#4285F4"


def gcp(p, label, x, y, w=170, h=56, color=GCP):
    return p.add(f"rounded=1;arcSize=12;html=1;whiteSpace=wrap;fillColor=#E8F0FE;strokeColor={color};strokeWidth=1.5;fontSize=11;", label, x, y, w, h)


# ---------- 1. Context ----------
p = Page("ctx", "1 System context", 1450, 680)
p.title("System context (C4 level 1)", "Live crypto trades from two venues, validated in Rust, modeled in BigQuery, shown on a live dashboard")
analyst = p.person("Analyst", 60, 200)
oncall = p.person("On-call", 60, 440)
app = p.box("<b>Market data platform</b><br>Cloud Run services, Pub/Sub,<br>BigQuery, Dataform", 440, 290, 320, 110, OURS)
cb = p.box("<b>Coinbase Exchange</b><br>WebSocket matches, no key", 900, 120, 280, 60, EXT)
kr = p.box("<b>Kraken</b><br>WebSocket v2 trade, no key", 900, 220, 280, 60, EXT)
ecb = p.box("<b>European Central Bank</b><br>daily euro reference rates (XML)", 900, 330, 280, 60, EXT)
mail = p.box("<b>Cloud Monitoring</b><br>dead-letter and lag alerts", 900, 450, 280, 60, EXT)
p.arrow(analyst, app, "dashboard, SQL on marts")
p.arrow(oncall, app, "alerts, quarantine table")
p.arrow(cb, app, "trades")
p.arrow(kr, app, "trades")
p.arrow(ecb, app, "FX, daily")
p.arrow(app, mail, "metrics")
p.legend(1220, 520)
pages.append(p)

# ---------- 2. Containers ----------
p = Page("cnt", "2 Containers", 1550, 820)
p.title("Containers (C4 level 2)", "Locally the same containers run on the Pub/Sub and BigQuery emulators (compose.yaml)")
ing = p.box("<b>feed-ingest</b> (Rust, Cloud Run)<br>WebSockets, normalize, publish<br>ordering key venue:symbol", 60, 200, 260, 80, OURS)
topic = p.queue("Pub/Sub trades-raw", 400, 215, 190, 50)
val = p.box("<b>validator</b> (Rust, Cloud Run)<br>pull 500, rules, insertAll,<br>ack after insert", 660, 200, 250, 80, OURS)
dlq = p.queue("trades-dead-letter<br>(after 5 deliveries)", 660, 360, 220, 56)
raw = p.db("<b>BigQuery raw</b><br>trades, quarantine, fx_rates", 990, 190, 220, 100)
df = p.box("<b>Dataform</b><br>stg, candles_1m (incremental),<br>spread, EUR prices, quality<br>+ 6 assertions", 990, 360, 230, 90, OURS)
an = p.db("<b>BigQuery analytics</b><br>marts", 1290, 360, 200, 90)
fx = p.box("<b>fx-loader</b> (Rust, Cloud Run job)<br>Cloud Scheduler, weekdays 16:30 CET", 990, 560, 250, 64, OURS)
api = p.box("<b>api</b> (Rust, Cloud Run)<br>JSON, 5 s cache", 1290, 560, 200, 64, OURS)
web = p.box("<b>Dashboard</b> React + shadcn", 1290, 700, 200, 50, OURS)
for a, b, t in [(ing, topic, "publish"), (topic, val, "pull"), (val, raw, "insertAll (insertId)"), (val, dlq, "nack x5"), (raw, df, "ref()"), (df, an, "tables"), (fx, raw, "rates"), (an, api, "queries"), (api, web, "/api")]:
    p.arrow(a, b, t)
p.legend(60, 600)
pages.append(p)

# ---------- 3. Deployment ----------
p = Page("dep", "3 Deployment (GCP)", 1550, 820)
p.title("Deployment on Google Cloud", "deploy/terraform (google provider 8.x); images from Cloud Build into Artifact Registry")
p.group("Google Cloud project (us-central1)", 40, 90, 1460, 700, GCP, dashed=False)
items = [
    ("Cloud Run: feed-ingest<br>min 1 / max 1, CPU always on", 90, 160), ("Cloud Run: validator<br>min 1 / max 5", 330, 160), ("Cloud Run: api<br>min 0 / max 10, public", 570, 160),
    ("Cloud Run job: fx-loader", 810, 160), ("Cloud Scheduler<br>fx-loader-daily", 1050, 160),
    ("Pub/Sub topic trades-raw<br>+ subscription (ordering, DLQ 5)", 90, 340), ("Pub/Sub trades-dead-letter<br>+ inspect subscription", 330, 340),
    ("BigQuery raw<br>trades: DAY partition, cluster symbol, venue", 570, 340), ("BigQuery analytics + assertions", 810, 340),
    ("Dataform repository<br>release every 30 min, run every 5 min", 1050, 340),
    ("Artifact Registry<br>keep last 20 images", 90, 520), ("Cloud Build trigger<br>push to main", 330, 520), ("Workload Identity Federation<br>GitHub main branch only", 570, 520),
    ("Cloud Monitoring<br>dead letters > 0, lag > 120 s", 810, 520), ("Service accounts<br>one per service, least privilege", 1050, 520),
]
for label, x, y in items:
    gcp(p, label, x, y, 210, 64)
pages.append(p)

# ---------- 4. Data flow ----------
p = Page("df", "4 Data flow", 1550, 640)
p.title("Data flow: a trade from the venue to the dashboard", "Dedupe happens three times: memory, insertId, staging")
steps = ["WebSocket message", "normalize to Trade<br>id = venue:symbol:trade_id", "Pub/Sub<br>ordering key", "validator rules<br>reject / flag / accept", "raw.trades<br>(insertId)", "stg_trades<br>first ingest per id", "candles_1m<br>MERGE last 10 min", "spread, EUR, quality", "api cache 5 s", "dashboard"]
prev = None
boxes = []
for i, s in enumerate(steps):
    x = 40 + (i % 5) * 300
    y = 140 if i < 5 else 360
    b = p.box(s, x, y, 230, 60, DATA if "raw" in s or "stg" in s or "candles" in s else OURS)
    if prev:
        p.arrow(prev, b, "")
    prev = b
    boxes.append(b)
q = p.box("raw.quarantine<br>(reason + payload)", 940, 260, 230, 50, RED)
p.arrow(boxes[3], q, "rejected", RED)
pages.append(p)

# ---------- 5. Sequence ----------
p = Page("seq", "5 Sequence: validation with failure paths", 1600, 860)
p.title("Sequence: one batch through the validator (failure paths in red)", "")
cols = [("Venue", EXT), ("feed-ingest", OURS), ("Pub/Sub", DATA), ("validator", OURS), ("BigQuery", DATA), ("Dataform", OURS)]
xs = lifelines(p, cols, gap=250, height=740)
y = 160
for a, b, t, c in [
    (0, 1, "match / trade message", "#212529"),
    (1, 2, "publish, ordering key coinbase:BTC-USD", "#212529"),
    (3, 2, "pull up to 500", "#212529"),
    (3, 3, "rules: jump > 10% rejected, late flagged", "#212529"),
    (3, 4, "insertAll trades + quarantine (insertId = id)", "#212529"),
    (3, 2, "ack batch", "#212529"),
    (4, 3, "insert failed (5xx)", RED),
    (3, 2, "nack batch: redelivered with backoff", RED),
    (2, 2, "after 5 deliveries: dead-letter topic, alert", RED),
    (1, 0, "socket silent 30 s: reconnect, backoff to 60 s", RED),
    (5, 4, "every 5 min: stg dedupe, candles MERGE, assertions", "#212529"),
    (5, 5, "assertion fails: run marked failed, marts keep last good data", RED),
]:
    msg(p, xs, a, b, t, y, c)
    y += 48
pages.append(p)

# ---------- 6. Use cases ----------
p = Page("uc", "6 Use cases", 1300, 640)
p.title("Use cases", "")
an_ = p.person("Analyst", 60, 200)
oc = p.person("On-call", 60, 440)
p.group("Market data platform", 260, 90, 760, 520, OURS, dashed=False)
uc = {}
for i, t in enumerate(["Watch live prices by venue", "Compare venues (spread in bps)", "Query marts in BigQuery", "Read data quality per hour", "Inspect quarantined trades", "Replay dead letters after a fix"]):
    uc[t] = p.add(f"ellipse;html=1;whiteSpace=wrap;fillColor={FILL[OURS]};strokeColor={OURS};fontSize=11;", t, 320 + (i % 2) * 360, 140 + (i // 2) * 150, 300, 60)
for t in list(uc)[:4]:
    p.line(an_, uc[t])
for t in list(uc)[3:]:
    p.line(oc, uc[t])
pages.append(p)

# ---------- 7. Modules ----------
p = Page("mod", "7 Modules", 1400, 640)
p.title("Rust workspace and other parts", "")
m = {
    "market": (520, 120, "<b>crates/market</b><br>trade, venues, rules, bigquery, pubsub"),
    "ingest": (80, 320, "<b>services/feed-ingest</b>"), "val": (380, 320, "<b>services/validator</b>"),
    "fx": (680, 320, "<b>services/fx-loader</b>"), "api": (980, 320, "<b>services/api</b>"),
    "df": (80, 500, "<b>dataform/</b> SQLX models"), "tr": (380, 500, "<b>scripts/transform.py</b><br>local Dataform runner"),
    "web": (980, 500, "<b>web/</b> dashboard"), "tf": (680, 500, "<b>deploy/terraform</b>"),
}
mid = {k: p.box(t, x, y, 260, 60, OURS) for k, (x, y, t) in m.items()}
for a in ["ingest", "val", "fx", "api"]:
    p.arrow(mid[a], mid["market"])
p.arrow(mid["tr"], mid["df"])
p.arrow(mid["web"], mid["api"])
pages.append(p)

# ---------- 8. ERD ----------
p = Page("erd", "8 Data model", 1500, 760)
p.title("BigQuery tables", "raw (landing), analytics (Dataform), assertions")
t = {}
t["trades"] = p.table("raw.trades", ["id (dedupe key)", "venue, symbol, trade_id", "price, size, side", "traded_at (DAY partition)", "received_at, ingested_at", "flags ARRAY<STRING>"], 60, 120, DATA, 250)
t["q"] = p.table("raw.quarantine", ["id", "venue, symbol", "reason", "payload", "received_at (partition)"], 60, 380, DATA, 250)
t["fx"] = p.table("raw.fx_rates", ["rate_date, currency (key)", "base EUR", "rate", "source ECB"], 60, 580, DATA, 250)
t["stg"] = p.table("analytics.stg_trades", ["one row per id", "uniqueKey id, nonNull, price > 0"], 420, 120, OURS, 260)
t["sfx"] = p.table("analytics.stg_fx_rates", ["one row per date, currency"], 420, 580, OURS, 260)
t["c"] = p.table("analytics.candles_1m (incremental)", ["venue, symbol, minute (uniqueKey)", "open, high, low, close", "volume, vwap, trades", "low <= open/close <= high"], 780, 120, OURS, 280)
t["sp"] = p.table("analytics.cross_venue_spread", ["symbol, minute", "coinbase_close, kraken_close", "spread_bps"], 1160, 80, OURS, 270)
t["eur"] = p.table("analytics.prices_eur", ["venue, symbol, minute", "close_usd, close_eur, fx_date"], 1160, 300, OURS, 270)
t["dq"] = p.table("analytics.data_quality", ["venue, hour", "accepted, flagged, rejected", "duplicates_removed", "delay p50 / p95"], 780, 420, OURS, 280)
for a, b in [("stg", "trades"), ("sfx", "fx"), ("c", "stg"), ("sp", "c"), ("eur", "c"), ("eur", "sfx"), ("dq", "stg"), ("dq", "q")]:
    p.arrow(t[a], t[b], "ref")
pages.append(p)

# ---------- 9. State ----------
p = Page("sm", "9 State machines", 1400, 600)
p.title("State machines", "A trade message (top) and a venue connection (bottom)")
d0 = p.dot(50, 165)
pub = p.state("published", 120, 150)
pulled = p.state("pulled (lease 60 s)", 340, 150)
ok = p.state("accepted / flagged<br>in raw.trades", 600, 90, DATA, 180)
rej = p.state("rejected<br>in raw.quarantine", 600, 210, EXT, 180)
dead = p.state("dead letter", 880, 150, RED)
p.arrow(d0, pub, "")
p.arrow(pub, pulled, "delivered")
p.arrow(pulled, ok, "insert ok, ack")
p.arrow(pulled, rej, "rule failed, ack")
p.arrow(pulled, pub, "nack / lease expired", dashed=True, points=[(415, 120), (195, 120)])
p.arrow(pulled, dead, "5th failed delivery", RED, points=[(415, 280), (955, 280)])
e0 = p.dot(50, 435)
con = p.state("connecting", 120, 420)
sub = p.state("subscribed", 360, 420, DATA)
back = p.state("backoff 1 s to 60 s", 620, 420, RED, 180)
p.arrow(e0, con, "")
p.arrow(con, sub, "subscribe sent")
p.arrow(sub, back, "silent 30 s / closed")
p.arrow(con, back, "connect failed", points=[(195, 520), (710, 520)])
p.arrow(back, con, "retry", dashed=True, points=[(710, 390), (195, 390)])
pages.append(p)

OUT.parent.mkdir(parents=True, exist_ok=True)
OUT.write_text('<mxfile host="generate_diagrams.py">' + "".join(pg.xml() for pg in pages) + "</mxfile>\n", encoding="utf-8")
print(f"{OUT}: {len(pages)} pages")
