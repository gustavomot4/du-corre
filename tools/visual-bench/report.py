#!/usr/bin/env python3
"""Offline report for the visual-bench frame-time rounds (Python stdlib only).

Reads generated/visual-bench/<rodada>/ (manifest, per-round meta + CSVs), applies
the refusal rules, computes the statistics and writes report.md + summary.json.
"""
import argparse
import csv
import json
import math
import sys
from pathlib import Path

CSV_COLUMNS = ["index", "time_ms", "frame_ms", "gpu_ms", "render_cpu_ms", "draw_calls"]
THRESH_16 = 16.67
THRESH_33 = 33.33
DEFAULT_MIN = {"real": (50.0, 600), "quick": (2.0, 60)}
UNAVAILABLE = "indisponível"
AGG_METRICS = ["median", "p95", "p99", "mean", "worst", "fps_effective",
               "low_1pct_fps", "share_over_16_67", "share_over_33_33"]


class BenchDataError(Exception):
    """Invalid or incomplete bench data; the message is user-facing (pt-BR)."""


# ---------------------------------------------------------------- statistics

def median(values):
    if not values:
        raise BenchDataError("Sem amostras para calcular a mediana.")
    s = sorted(values)
    n = len(s)
    mid = n // 2
    return s[mid] if n % 2 else (s[mid - 1] + s[mid]) / 2.0


def percentile_nearest_rank(values, p):
    """Nearest-rank: element at index ceil(p/100*n)-1 of the ascending list."""
    if not values:
        raise BenchDataError("Sem amostras para calcular percentil.")
    s = sorted(values)
    n = len(s)
    # Integer ceil avoids float artifacts such as 0.95*100 != 95.
    rank = -((-int(p) * n) // 100)
    return s[max(1, min(n, rank)) - 1]


def frame_stats(frame_ms):
    """Statistics of one window of frame times (ms)."""
    n = len(frame_ms)
    if n == 0:
        raise BenchDataError("Sem amostras: nenhum quadro para calcular estatísticas.")
    for v in frame_ms:
        if not math.isfinite(v) or v <= 0:
            raise BenchDataError("Tempo de quadro inválido (zero, negativo ou não finito).")
    total = math.fsum(frame_ms)
    duration_s = total / 1000.0
    k = max(1, math.ceil(0.01 * n))
    slowest = sorted(frame_ms, reverse=True)[:k]
    return {
        "n": n,
        "duration_s": duration_s,
        "fps_effective": n / duration_s,
        "mean": total / n,
        "median": median(frame_ms),
        "p95": percentile_nearest_rank(frame_ms, 95),
        "p99": percentile_nearest_rank(frame_ms, 99),
        "worst": max(frame_ms),
        "share_over_16_67": sum(1 for v in frame_ms if v > THRESH_16) / n,
        "share_over_33_33": sum(1 for v in frame_ms if v > THRESH_33) / n,
        "low_1pct_k": k,
        "low_1pct_fps": 1000.0 / (math.fsum(slowest) / k),
    }


def timing_stats(values):
    """GPU / render CPU series: all zeros means the engine gave nothing."""
    positive = [v for v in values if v > 0]
    if not positive:
        return {"available": False, "n": 0, "median": None, "p95": None, "p99": None}
    return {"available": True, "n": len(positive), "median": median(positive),
            "p95": percentile_nearest_rank(positive, 95),
            "p99": percentile_nearest_rank(positive, 99)}


def spread(values):
    """median, min, max and spread_pct = (max-min)/median*100 over rounds."""
    if not values:
        return None
    med = median(values)
    lo, hi = min(values), max(values)
    return {"median": med, "min": lo, "max": hi,
            "spread_pct": ((hi - lo) / med * 100.0) if med else None}


# -------------------------------------------------------------------- loading

def _to_float(text, column, line):
    try:
        v = float(text)
    except (TypeError, ValueError):
        raise BenchDataError(
            f"Dados incompletos: valor não numérico '{text}' na coluna {column} (linha {line}).")
    if not math.isfinite(v):
        raise BenchDataError(
            f"Dados incompletos: valor não finito na coluna {column} (linha {line}).")
    return v


def load_csv(path, allow_empty=False):
    """Load a bench CSV into {column: [floats]}. Raises BenchDataError."""
    path = Path(path)
    if not path.is_file():
        raise BenchDataError(f"Arquivo ausente: {path.name}.")
    try:
        text = path.read_text(encoding="utf-8-sig")
    except (OSError, UnicodeDecodeError) as exc:
        raise BenchDataError(f"Não foi possível ler {path.name}: {exc}.")
    if not text.strip():
        raise BenchDataError(f"Arquivo vazio: {path.name}.")
    reader = csv.reader(text.splitlines())
    header = [h.strip() for h in next(reader)]
    missing = [c for c in CSV_COLUMNS if c not in header]
    if missing:
        raise BenchDataError(
            f"Dados incompletos: coluna ausente em {path.name}: {', '.join(missing)}.")
    cols = {c: [] for c in CSV_COLUMNS}
    pos = {c: header.index(c) for c in CSV_COLUMNS}
    for line, row in enumerate(reader, start=2):
        if not row or all(not cell.strip() for cell in row):
            continue
        for c in CSV_COLUMNS:
            if pos[c] >= len(row):
                raise BenchDataError(
                    f"Dados incompletos: linha {line} de {path.name} sem a coluna {c}.")
            cols[c].append(_to_float(row[pos[c]].strip(), c, line))
    if not cols["frame_ms"] and not allow_empty:
        raise BenchDataError(f"Arquivo só com cabeçalho, sem amostras: {path.name}.")
    return cols


def _load_json(path, what):
    path = Path(path)
    if not path.is_file():
        raise BenchDataError(f"Arquivo ausente: {path.name} ({what}).")
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as exc:
        raise BenchDataError(f"{what} ilegível ({path.name}): {exc}.")


def _need(meta, *keys):
    cur = meta
    for k in keys:
        if not isinstance(cur, dict) or k not in cur:
            raise BenchDataError(f"Dados incompletos: meta sem '{'.'.join(keys)}'.")
        cur = cur[k]
    return cur


def validate_meta(meta):
    """Refusal rules that depend only on the metadata. Raises BenchDataError."""
    display = _need(meta, "observed", "display_driver")
    window = _need(meta, "observed", "window_size")
    if display == "headless" or window is None:
        raise BenchDataError("Sem janela gráfica (modo headless ou janela inexistente).")
    viewport = _need(meta, "observed", "viewport_size")
    rw, rh = _need(meta, "requested", "width"), _need(meta, "requested", "height")
    if viewport is None or list(viewport) != [rw, rh]:
        raise BenchDataError(
            f"Resolução diferente: viewport {viewport} em vez de [{rw}, {rh}].")
    vsync_req = _need(meta, "requested", "vsync")
    vsync_obs = _need(meta, "observed", "vsync_mode")
    if (vsync_obs == "disabled") == bool(vsync_req):
        pedido = "ligado" if vsync_req else "desligado"
        raise BenchDataError(f"VSync diferente do pedido: pedido {pedido}, observado '{vsync_obs}'.")
    lost = _need(meta, "observed", "focus_lost_count")
    if lost is None or lost > 0:
        raise BenchDataError(f"A janela perdeu o foco ({lost} vez(es)) durante a rodada.")
    code = _need(meta, "exit_code")
    if code != 0:
        raise BenchDataError(f"O Godot terminou com código de saída {code}.")
    errors = _need(meta, "engine_errors")
    if errors:
        raise BenchDataError(f"O motor registrou {len(errors)} erro(s): {errors[0]}")


def load_round(rodada_dir, scenario, rnd, min_seconds, min_frames):
    """Load one round. Returns a dict with accepted True/False; never raises."""
    rodada_dir = Path(rodada_dir)
    tag = f"{scenario}-r{rnd}"
    out = {"tag": tag, "scenario": scenario, "round": rnd, "accepted": False,
           "reason": None, "meta": None, "stats": None, "gpu": None,
           "render_cpu": None, "warmup": None, "draw_calls_median": None}
    try:
        meta = _load_json(rodada_dir / f"{tag}-meta.json", "metadados")
        out["meta"] = meta
        frames = load_csv(rodada_dir / f"{tag}-frames.csv")
        warm = load_csv(rodada_dir / f"{tag}-warmup.csv", allow_empty=True)
        validate_meta(meta)
        zero = [v for v in frames["frame_ms"] if v <= 0]
        if zero:
            raise BenchDataError("Tempo de quadro igual a zero ou negativo encontrado.")
        stats = frame_stats(frames["frame_ms"])
        if stats["n"] < min_frames or stats["duration_s"] < min_seconds:
            raise BenchDataError(
                f"Amostras insuficientes: {stats['n']} quadros em {stats['duration_s']:.2f} s "
                f"(mínimo {min_frames} quadros e {min_seconds:g} s).")
        out["stats"] = stats
        out["gpu"] = timing_stats(frames["gpu_ms"])
        out["render_cpu"] = timing_stats(frames["render_cpu_ms"])
        out["draw_calls_median"] = median(frames["draw_calls"])
        wf = warm["frame_ms"]
        out["warmup"] = {
            "n": len(wf),
            "over_33_33": sum(1 for v in wf if v > THRESH_33),
            "worst": max(wf) if wf else None,
            "phases_ms": meta.get("phases_ms"),
        }
        out["accepted"] = True
    except BenchDataError as exc:
        out["reason"] = str(exc)
    return out


def load_run(rodada_dir, min_seconds=None, min_frames=None):
    """Load manifest and every round. Returns (manifest, rounds, thresholds)."""
    rodada_dir = Path(rodada_dir)
    manifest = _load_json(rodada_dir / "manifest.json", "manifesto")
    for key in ("scenarios", "rounds", "mode"):
        if key not in manifest:
            raise BenchDataError(f"Manifesto sem '{key}'.")
    mode = manifest["mode"]
    dflt_s, dflt_n = DEFAULT_MIN.get(mode, DEFAULT_MIN["real"])
    th = {"min_seconds": dflt_s if min_seconds is None else min_seconds,
          "min_frames": dflt_n if min_frames is None else min_frames}
    rounds = [load_round(rodada_dir, sc, r, th["min_seconds"], th["min_frames"])
              for sc in manifest["scenarios"] for r in range(1, int(manifest["rounds"]) + 1)]
    return manifest, rounds, th


# ---------------------------------------------------------------- aggregation

def aggregate_scenario(rounds):
    """Across-round aggregation of the accepted rounds of one scenario."""
    ok = [r for r in rounds if r["accepted"]]
    agg = {"accepted_rounds": len(ok), "total_rounds": len(rounds), "metrics": {},
           "gpu_median": None, "render_cpu_median": None}
    if not ok:
        return agg
    for m in AGG_METRICS:
        agg["metrics"][m] = spread([r["stats"][m] for r in ok])
    for key, field in (("gpu_median", "gpu"), ("render_cpu_median", "render_cpu")):
        vals = [r[field]["median"] for r in ok if r[field]["available"]]
        agg[key] = spread(vals)
    return agg


def compare(base, other):
    """Compare another scenario to the baseline (aggregates from aggregate_scenario)."""
    def one(b, o):
        if b is None or o is None:
            return None
        delta = o["median"] - b["median"]
        noise = max(b["max"] - b["min"], o["max"] - o["min"])
        return {"baseline": b["median"], "other": o["median"], "delta_ms": delta,
                "delta_pct": (delta / b["median"] * 100.0) if b["median"] else None,
                "noise_band_ms": noise,
                "verdict": "acima do ruído" if abs(delta) > noise else "dentro do ruído"}
    bm = base["metrics"].get("median")
    om = other["metrics"].get("median")
    return {"frame_ms": one(bm, om), "gpu_ms": one(base["gpu_median"], other["gpu_median"])}


# ------------------------------------------------------------------ rendering

def f2(v):
    if v is None:
        return UNAVAILABLE
    return f"{v:.2f}"


def pct(v):
    return UNAVAILABLE if v is None else f"{v * 100:.2f}%"


def _table(headers, rows):
    lines = ["| " + " | ".join(headers) + " |",
             "|" + "|".join(["---"] * len(headers)) + "|"]
    lines += ["| " + " | ".join(str(c) for c in row) + " |" for row in rows]
    return lines


def _mib(v):
    return UNAVAILABLE if v is None else f"{v / 1048576:.2f}"


def build_summary(manifest, rounds, th):
    scenarios = list(manifest["scenarios"])
    per = {sc: [r for r in rounds if r["scenario"] == sc] for sc in scenarios}
    aggs = {sc: aggregate_scenario(per[sc]) for sc in scenarios}
    base = scenarios[0] if scenarios else None
    comps = {}
    if base and aggs[base]["accepted_rounds"]:
        for sc in scenarios[1:]:
            if aggs[sc]["accepted_rounds"]:
                comps[sc] = compare(aggs[base], aggs[sc])
    return {
        "schema": 1, "rodada": manifest.get("rodada"), "mode": manifest["mode"],
        "baseline": base, "thresholds": th,
        "rounds": [{"tag": r["tag"], "scenario": r["scenario"], "round": r["round"],
                    "accepted": r["accepted"], "reason": r["reason"],
                    "stats": r["stats"], "gpu_ms": r["gpu"], "render_cpu_ms": r["render_cpu"],
                    "draw_calls_median": r["draw_calls_median"], "warmup": r["warmup"]}
                   for r in rounds],
        "scenarios": aggs, "comparisons": comps,
        "refused": [{"tag": r["tag"], "reason": r["reason"]} for r in rounds if not r["accepted"]],
    }


def render_report(manifest, rounds, th, summary):
    mode = manifest["mode"]
    L = [f"# Relatório de medição visual — rodada {manifest.get('rodada', '?')}", ""]
    if mode == "quick":
        L += ["> **Modo rápido: validação, não é medição.** Os números abaixo servem só "
              "para conferir que a ferramenta funciona; não use para decidir otimizações.", ""]
    L += [f"- Modo: {mode}",
          f"- Cenários (primeiro = referência): {', '.join(manifest['scenarios'])}",
          f"- Rodadas por cenário: {manifest['rounds']}; aquecimento {manifest.get('warmup_s')} s; "
          f"janela de medição {manifest.get('duration_s')} s",
          f"- Cache de shaders: {manifest.get('shader_cache', UNAVAILABLE)}",
          f"- Limiares de aceitação: {th['min_seconds']:g} s e {th['min_frames']} quadros",
          f"- Comando: `{' '.join(manifest.get('command', []))}`", ""]

    L += ["## Fórmulas", "",
          "- `n` = quadros da janela; `duração` = soma(frame_ms)/1000; "
          "`FPS efetivo` = n / duração.",
          "- `média` = soma/n; `mediana` clássica (média dos dois centrais se n par).",
          "- `p95`/`p99` por posto mais próximo: lista crescente, elemento de índice "
          "ceil(p/100·n)−1.",
          "- `pior` = máximo; `>16,67 ms` e `>33,33 ms` = quadros acima do limiar / n.",
          "- `1% low (FPS)` = 1000 / média dos k quadros mais lentos, com k = max(1, ceil(0,01·n)).",
          "- `gpu_ms` e `render_cpu_ms` rodam em paralelo ao quadro: ficam em colunas próprias e "
          "nunca são somados ao tempo de quadro nem entre si.",
          "- Entre rodadas: mediana dos valores por rodada, mínimo, máximo e "
          "variação = (máx−mín)/mediana·100.", ""]

    accepted = [r for r in rounds if r["accepted"]]
    L += ["## Rodadas recusadas", ""]
    refused = [r for r in rounds if not r["accepted"]]
    if refused:
        L += _table(["Rodada", "Motivo"], [(r["tag"], r["reason"]) for r in refused])
        L += ["", "Rodadas recusadas ficam fora de todas as estatísticas."]
    else:
        L += ["Nenhuma: todas as rodadas foram aceitas."]
    L += [""]

    L += ["## Resultado por rodada (frame_ms)", ""]
    rows = []
    for r in accepted:
        s = r["stats"]
        rows.append((r["tag"], s["n"], f2(s["duration_s"]), f2(s["fps_effective"]), f2(s["mean"]),
                     f2(s["median"]), f2(s["p95"]), f2(s["p99"]), f2(s["worst"]),
                     pct(s["share_over_16_67"]), pct(s["share_over_33_33"]),
                     f2(s["low_1pct_fps"])))
    if rows:
        L += _table(["Rodada", "Amostras", "Duração (s)", "FPS efetivo", "Média (ms)",
                     "Mediana (ms)", "p95 (ms)", "p99 (ms)", "Pior (ms)", ">16,67 ms",
                     ">33,33 ms", "1% low (FPS)"], rows)
    else:
        L += ["Nenhuma rodada aceita."]
    L += [""]

    L += ["## GPU e custo de render por rodada (colunas próprias, em paralelo ao quadro)", ""]
    rows = []
    for r in accepted:
        g, c = r["gpu"], r["render_cpu"]
        rows.append((r["tag"],
                     f2(g["median"]), f2(g["p95"]), f2(g["p99"]),
                     f2(c["median"]), f2(c["p95"]), f2(c["p99"]),
                     f2(r["draw_calls_median"])))
    if rows:
        L += _table(["Rodada", "GPU mediana (ms)", "GPU p95", "GPU p99",
                     "Render CPU mediana (ms)", "Render CPU p95", "Render CPU p99",
                     "Draw calls (mediana)"], rows)
    L += [""]

    L += ["## Agregado entre rodadas por cenário", ""]
    for sc in manifest["scenarios"]:
        a = summary["scenarios"][sc]
        L += [f"### {sc}", "",
              f"Rodadas aceitas: {a['accepted_rounds']} de {a['total_rounds']}."]
        if a["accepted_rounds"]:
            rows = [(m, f2(a["metrics"][m]["median"]), f2(a["metrics"][m]["min"]),
                     f2(a["metrics"][m]["max"]), f2(a["metrics"][m]["spread_pct"]))
                    for m in AGG_METRICS]
            for label, key in (("gpu_ms (mediana por rodada)", "gpu_median"),
                               ("render_cpu_ms (mediana por rodada)", "render_cpu_median")):
                sp = a[key]
                rows.append((label, f2(sp["median"]) if sp else UNAVAILABLE,
                             f2(sp["min"]) if sp else UNAVAILABLE,
                             f2(sp["max"]) if sp else UNAVAILABLE,
                             f2(sp["spread_pct"]) if sp else UNAVAILABLE))
            L += [""] + _table(["Métrica", "Mediana", "Mín", "Máx", "Variação (%)"], rows)
        L += [""]

    L += ["## Comparação com a referência", ""]
    base = summary["baseline"]
    if summary["comparisons"]:
        rows = []
        for sc, c in summary["comparisons"].items():
            for label, key in (("frame_ms", "frame_ms"), ("gpu_ms", "gpu_ms")):
                v = c[key]
                if v is None:
                    rows.append((sc, label, UNAVAILABLE, UNAVAILABLE, UNAVAILABLE,
                                 UNAVAILABLE, UNAVAILABLE, UNAVAILABLE))
                else:
                    rows.append((sc, label, f2(v["baseline"]), f2(v["other"]),
                                 f2(v["delta_ms"]), f2(v["delta_pct"]),
                                 f2(v["noise_band_ms"]), v["verdict"]))
        L += [f"Referência: **{base}**. Faixa de ruído = maior (máx−mín) entre as medianas "
              "por rodada dos dois cenários.", ""]
        L += _table(["Cenário", "Métrica", "Referência (ms)", "Cenário (ms)", "Delta (ms)",
                     "Delta (%)", "Faixa de ruído (ms)", "Veredito"], rows)
    else:
        L += ["Sem comparação: é preciso rodada aceita na referência e em outro cenário."]
    L += [""]

    L += ["## Aquecimento (carregamento e compilação de shaders)", ""]
    rows = []
    for r in accepted:
        w = r["warmup"]
        ph = w["phases_ms"] or {}
        rows.append((r["tag"], w["n"], w["over_33_33"], f2(w["worst"]),
                     f2(ph.get("engine_to_adapter_ready")), f2(ph.get("scene_build")),
                     f2(ph.get("first_frame")), f2(ph.get("warmup")), f2(ph.get("measure"))))
    if rows:
        L += _table(["Rodada", "Quadros", "Quadros >33,33 ms", "Pior (ms)", "Motor→adaptador (ms)",
                     "Montagem da cena (ms)", "Primeiro quadro (ms)", "Aquecimento (ms)",
                     "Medição (ms)"], rows)
        L += ["", "Engasgos no aquecimento e custo estável aparecem separados: só a janela de "
              "medição entra nas estatísticas acima."]
    L += [""]

    L += ["## Hardware e condições", ""]
    metas = [r["meta"] for r in rounds if r["meta"]]
    ref = next((r["meta"] for r in accepted), metas[0] if metas else None)
    if ref:
        h, o, q, g = ref.get("host", {}), ref.get("observed", {}), ref.get("requested", {}), ref.get("git", {})
        win, vp = o.get("window_size"), o.get("viewport_size")
        scale = o.get("scale_3d")
        internal = (f"{vp[0] * scale:.0f}x{vp[1] * scale:.0f}"
                    if vp and isinstance(scale, (int, float)) else UNAVAILABLE)
        ram = h.get("ram_bytes")
        kv = [("GPU", h.get("gpu")), ("Adaptador (Godot)", o.get("adapter_name")),
              ("Driver gráfico", h.get("gpu_driver")), ("API", o.get("api_version")),
              ("CPU", h.get("cpu")),
              ("RAM", f"{ram / 1073741824:.1f} GiB" if ram else None),
              ("SO", h.get("os")), ("Godot", o.get("godot_version")),
              ("Renderizador", f"{o.get('rendering_driver')} / {o.get('rendering_method')}"),
              ("Janela", f"{win[0]}x{win[1]}" if win else None),
              ("Resolução 3D interna", internal),
              ("Resolução de saída", f"{vp[0]}x{vp[1]}" if vp else None),
              ("Escala 3D", scale), ("VSync pedido", q.get("vsync")),
              ("VSync observado", o.get("vsync_mode")), ("Limite de quadros", q.get("max_fps")),
              ("Tela (Hz)", h.get("display_refresh_hz")),
              ("Cache de shaders", q.get("shader_cache")),
              ("Revisão", g.get("revision"))]
        L += _table(["Item", "Valor"], [(k, UNAVAILABLE if v in (None, "") else v) for k, v in kv])
        dirty = g.get("dirty") or []
        L += ["", f"Arquivos locais alterados (hash SHA-256): {len(dirty)}."]
        if dirty:
            L += [""] + _table(["Arquivo", "Estado", "SHA-256"],
                               [(d.get("path"), d.get("status"), d.get("sha256") or UNAVAILABLE)
                                for d in dirty])
        copied = ref.get("copied_files") or {}
        if copied:
            L += ["", "Arquivos copiados para o projeto temporário:", ""]
            L += _table(["Arquivo", "SHA-256"], sorted(copied.items()))
    else:
        L += ["Sem metadados disponíveis."]
    L += [""]

    L += ["## Memória rastreada pelo Godot", "",
          "Valores do monitor interno do Godot (MiB); não representam a VRAM total do processo.", ""]
    rows = []
    for r in accepted:
        m = r["meta"].get("memory_bytes") or {}
        rows.append((r["tag"], _mib(m.get("video_mem_used")), _mib(m.get("texture_mem_used")),
                     _mib(m.get("buffer_mem_used")), _mib(m.get("static_mem"))))
    if rows:
        L += _table(["Rodada", "Vídeo", "Texturas", "Buffers", "Estática"], rows)
    L += [""]

    L += ["## Métricas indisponíveis", ""]
    missing = []
    if accepted and not any(r["gpu"]["available"] for r in accepted):
        missing.append("Tempo de GPU por quadro (o motor devolveu só zeros).")
    elif any(not r["gpu"]["available"] for r in accepted):
        missing.append("Tempo de GPU ausente em parte das rodadas.")
    if accepted and not any(r["render_cpu"]["available"] for r in accepted):
        missing.append("Tempo de CPU de render por quadro (o motor devolveu só zeros).")
    missing += ["VRAM total do processo (só a memória rastreada pelo Godot).",
                "Latência da apresentação até a tela.",
                "Tempos de GPU por passada de render."]
    L += [f"- {m}" for m in missing]
    L += [""]
    return "\n".join(L)


# ------------------------------------------------------------------------ CLI

class _Parser(argparse.ArgumentParser):
    def error(self, message):
        self.print_usage(sys.stderr)
        print(f"erro: {message}", file=sys.stderr)
        sys.exit(1)


def main(argv=None):
    p = _Parser(prog="report.py", description="Relatório da rodada de medição visual.")
    p.add_argument("rodada_dir")
    p.add_argument("--min-seconds", type=float, default=None)
    p.add_argument("--min-frames", type=int, default=None)
    args = p.parse_args(argv)
    d = Path(args.rodada_dir)
    if not d.is_dir():
        print(f"erro: pasta da rodada não encontrada: {d}", file=sys.stderr)
        return 1
    try:
        manifest, rounds, th = load_run(d, args.min_seconds, args.min_frames)
    except BenchDataError as exc:
        print(f"erro: {exc}", file=sys.stderr)
        return 1
    summary = build_summary(manifest, rounds, th)
    (d / "report.md").write_text(render_report(manifest, rounds, th, summary), encoding="utf-8")
    (d / "summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False, allow_nan=False), encoding="utf-8")
    print(d / "report.md")
    return 0 if not summary["refused"] else 2


if __name__ == "__main__":
    sys.exit(main())
