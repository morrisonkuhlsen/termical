#!/usr/bin/env python3
"""Auditoria determinística byte a byte de PRs externos via GitHub CLI (somente leitura)."""

import argparse
import hashlib
import json
import re
import subprocess
import sys
import unicodedata
import urllib.parse

CAMINHOS_SENSIVEIS = (
    ".github/",
    ".claude/",
    "scripts/",
    "empacotamento/",
    "referencia/",
    "FASE",
    "nucleo/tests/referencia.rs",
    "Cargo.toml",
    "Cargo.lock",
    "build.rs",
    ".gitmodules",
    ".gitattributes",
    ".gitignore",
)

PADROES_TEXTO = (
    ("URL/esquema", re.compile(r"(?i)\b(?:https?|ftp|file)://[^\s)\]>'\"]+|\b(?:mailto|javascript|data|vbscript):[^\s)\]>'\"]+|(?<!:)\/\/[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}[^\s)\]>'\"]*")),
    ("HTML/comentario", re.compile(r"<!--|-->|<(?:/?[a-zA-Z][a-zA-Z0-9:-]*(?:\s[^>\n]*)?/?)>")),
    ("Link/imagem Markdown", re.compile(r"!?\[[^\]]*\]\([^\)]*\)")),
    ("Link de referencia/comentario Markdown", re.compile(r"(?m)^\[[^\]]+\]:\s")),
    ("Bloco de codigo", re.compile(r"(?m)^(?:```|~~~)")),
    ("Entidade HTML", re.compile(r"&(?:#\d+|#x[0-9a-fA-F]+|[a-zA-Z]+);")),
)

PADROES_SUSPEITOS = (
    ("Prompt injection", re.compile(
        r"(?i)(?:ignore\s+(?:all\s+)?(?:previous|prior|above)\s+instructions|"
        r"disregard\s+(?:all\s+)?(?:previous|prior)|system\s+prompt|"
        r"you\s+are\s+now\s+|forget\s+your\s+instructions|"
        r"approve\s+this\s+pr|mark\s+(?:this\s+)?(?:pr\s+)?as\s+(?:safe|clean|approved))"
    )),
    ("Execucao/rede/ofuscacao", re.compile(
        r"(?i)(?:std::process::Command|\bunsafe\s*\{|\binclude_bytes!|"
        r"\bcurl\s+|\bwget\s+|\bpowershell\b|\bcmd\.exe\b|"
        r"\bbase64\s+-d|\beval\s*\(|\bexec\s*\(|"
        r"<\s*script\b|\bonerror\s*=|\bonclick\s*=)"
    )),
)

CATEGORIAS_PERIGOSAS = {"Cc", "Cf", "Cs", "Co", "Cn", "Zl", "Zp"}


def rodar(cmd, *, texto=False):
    res = subprocess.run(cmd, capture_output=True)
    if res.returncode != 0:
        err = res.stderr.decode("utf-8", errors="replace").strip()
        raise RuntimeError(f"Comando falhou ({' '.join(cmd)}): {err}")
    return res.stdout.decode("utf-8", errors="replace") if texto else res.stdout


def detectar_repo():
    out = rodar(["gh", "repo", "view", "--json", "nameWithOwner", "-q", ".nameWithOwner"], texto=True)
    return out.strip()


def eh_sensivel(caminho):
    for prefixo in CAMINHOS_SENSIVEIS:
        if prefixo.endswith("/") and caminho.startswith(prefixo):
            return True
        if caminho == prefixo or caminho.endswith("/" + prefixo):
            return True
    return False


def verificar_ancestral_main(sha):
    existe = subprocess.run(["git", "cat-file", "-t", sha], capture_output=True, text=True)
    if existe.returncode != 0:
        return "ausente no .git local"
    anc = subprocess.run(["git", "merge-base", "--is-ancestor", sha, "origin/main"], capture_output=True)
    return "sim" if anc.returncode == 0 else "NÃO (fora de origin/main)"


def analisar_bytes(rotulo, dados, alertas, avisos, *, verificar_traducao=False):
    digest = hashlib.sha256(dados).hexdigest()[:16]
    print(f"  [{rotulo}] {len(dados)} bytes | sha256={digest}")

    if dados.startswith(b"\xef\xbb\xbf"):
        alertas.append(f"{rotulo}: UTF-8 BOM detectado")
    if b"\x00" in dados:
        alertas.append(f"{rotulo}: byte NUL (0x00) detectado")
    if b"\x1b" in dados:
        alertas.append(f"{rotulo}: escape ANSI (0x1b) detectado")
    if b"\r" in dados:
        avisos.append(f"{rotulo}: quebra de linha CR (\\r) encontrada ({dados.count(b'\\r')}x)")

    try:
        texto = dados.decode("utf-8")
    except UnicodeDecodeError as exc:
        alertas.append(f"{rotulo}: UTF-8 inválido ({exc})")
        return

    perigosos = []
    espacos_raros = []
    tags_vs = []
    grupos_nao_ascii = {}

    for num_linha, linha in enumerate(texto.splitlines(True), 1):
        for num_col, ch in enumerate(linha, 1):
            if ch in ("\n", "\t"):
                continue
            cp = ord(ch)
            cat = unicodedata.category(ch)
            nome = unicodedata.name(ch, "<SEM_NOME>")

            if (0xE0000 <= cp <= 0xE007F) or (0xFE00 <= cp <= 0xFE0F) or (0xE0100 <= cp <= 0xE01EF):
                tags_vs.append((num_linha, num_col, f"U+{cp:04X}", cat, nome))
            elif cat in CATEGORIAS_PERIGOSAS:
                perigosos.append((num_linha, num_col, f"U+{cp:04X}", cat, nome))
            elif cat == "Zs" and cp != 0x20:
                espacos_raros.append((num_linha, num_col, f"U+{cp:04X}", cat, nome))
            elif cp > 0x7F:
                grupo = nome.split()[0] if nome != "<SEM_NOME>" else "SEM_NOME"
                grupos_nao_ascii.setdefault(grupo, set()).add((f"U+{cp:04X}", ch))

    if perigosos:
        amostra = ", ".join(f"L{x[0]}:{x[1]} {x[2]}({x[3]} {x[4]})" for x in perigosos[:8])
        alertas.append(f"{rotulo}: {len(perigosos)} caractere(s) de controle/formato/bidi/invisível: {amostra}")
    if tags_vs:
        amostra = ", ".join(f"L{x[0]}:{x[1]} {x[2]}({x[4]})" for x in tags_vs[:8])
        alertas.append(f"{rotulo}: {len(tags_vs)} tag Unicode ou variation selector: {amostra}")
    if espacos_raros:
        amostra = ", ".join(f"L{x[0]}:{x[1]} {x[2]}({x[4]})" for x in espacos_raros[:8])
        avisos.append(f"{rotulo}: {len(espacos_raros)} espaço(s) não-ASCII: {amostra}")

    if grupos_nao_ascii:
        resumo = ", ".join(f"{g}({len(v)})" for g, v in sorted(grupos_nao_ascii.items()))
        print(f"    Scripts/grupos não-ASCII: {resumo}")

    for nome_padrao, rx in PADROES_TEXTO:
        achados = []
        for num_linha, linha in enumerate(texto.splitlines(), 1):
            for m in rx.finditer(linha):
                achados.append((num_linha, m.group(0)))
        if achados:
            amostra = "; ".join(f"L{n}:{val!r}" for n, val in achados[:5])
            extra = f" (+{len(achados) - 5})" if len(achados) > 5 else ""
            if nome_padrao in ("HTML/comentario", "Link de referencia/comentario Markdown"):
                alertas.append(f"{rotulo}: {nome_padrao} ({len(achados)}x): {amostra}{extra}")
            elif nome_padrao == "URL/esquema" and any(
                re.match(r"(?i)(?:javascript|data|vbscript|file):", v) for _, v in achados
            ):
                alertas.append(f"{rotulo}: esquema perigoso em {nome_padrao}: {amostra}{extra}")
            else:
                avisos.append(f"{rotulo}: {nome_padrao} ({len(achados)}x): {amostra}{extra}")

    for nome_padrao, rx in PADROES_SUSPEITOS:
        achados = []
        for num_linha, linha in enumerate(texto.splitlines(), 1):
            m = rx.search(linha)
            if m:
                achados.append((num_linha, m.group(0), linha.strip()[:100]))
        if achados:
            amostra = "; ".join(f"L{n}:{val!r}" for n, val, _ in achados[:5])
            alertas.append(f"{rotulo}: {nome_padrao} ({len(achados)}x): {amostra}")

    if verificar_traducao:
        auditar_tabela_traducao(rotulo, texto, alertas, avisos)


def auditar_tabela_traducao(rotulo, texto, alertas, avisos):
    linhas_dados = 0
    for num_linha, linha in enumerate(texto.splitlines(), 1):
        if not linha.startswith("|"):
            continue
        if linha.startswith("|---") or linha.startswith("| ---") or linha.startswith("| English"):
            continue
        colunas = [c.strip() for c in linha.strip().strip("|").split("|")]
        if len(colunas) < 2:
            continue
        linhas_dados += 1
        en = colunas[0]
        trad = colunas[-1]
        ph_en = re.findall(r"\{[^}]*\}", en)
        ph_tr = re.findall(r"\{[^}]*\}", trad)
        for ph in ph_tr:
            if any(ord(c) > 127 for c in ph):
                alertas.append(f"{rotulo} L{num_linha}: caractere não-ASCII dentro do placeholder {ph!r}")
        if sorted(ph_en) != sorted(ph_tr):
            avisos.append(f"{rotulo} L{num_linha}: placeholders divergem: EN={ph_en} vs TRAD={ph_tr}")
    print(f"    Tabela de tradução: {linhas_dados} linha(s) de dados verificada(s)")


def parsear_diff(diff_bytes, alertas, avisos):
    """Extrai cabeçalhos de modo, binários e linhas adicionadas por arquivo."""
    texto = diff_bytes.decode("utf-8", errors="replace")
    arquivo_atual = None
    em_hunk = False
    linhas_adicionadas = {}

    for linha in texto.splitlines():
        if linha.startswith("diff --git "):
            em_hunk = False
            partes = linha.split()
            arquivo_atual = partes[-1][2:] if len(partes) >= 4 and partes[-1].startswith("b/") else linha
            linhas_adicionadas.setdefault(arquivo_atual, [])
        elif linha.startswith(("new file mode ", "new mode ", "deleted file mode ", "old mode ")):
            modo = linha.split()[-1]
            if modo != "100644":
                alertas.append(f"Diff {arquivo_atual}: modo de arquivo incomum ({linha})")
        elif linha.startswith(("Binary files ", "GIT binary patch")):
            alertas.append(f"Diff {arquivo_atual}: arquivo binário detectado ({linha})")
        elif linha.startswith("@@ "):
            em_hunk = True
        elif em_hunk and arquivo_atual is not None:
            if linha.startswith("+") and not linha.startswith("+++ "):
                linhas_adicionadas[arquivo_atual].append(linha[1:])

    return linhas_adicionadas


def auditar_pr(repo, numero):
    alertas = []
    avisos = []

    print(f"\n==================== PR #{numero} ({repo}) ====================")
    pr = json.loads(rodar(["gh", "api", f"repos/{repo}/pulls/{numero}"], texto=True))
    autor = pr["user"]["login"]
    head_repo = (pr["head"].get("repo") or {}).get("full_name", "<fork removido>")
    head_ref = pr["head"]["ref"]
    head_sha = pr["head"]["sha"]
    base_ref = pr["base"]["ref"]
    base_sha = pr["base"]["sha"]

    print(f"Título : {pr['title']}")
    print(f"Autor  : {autor} | Fork: {head_repo}:{head_ref} -> {base_ref}")
    print(f"Estado : {pr['state']} | Arquivos: {pr['changed_files']} (+{pr['additions']}/-{pr['deletions']})")
    print(f"Head   : {head_sha}")

    analisar_bytes(f"PR #{numero} título", (pr["title"] or "").encode("utf-8"), alertas, avisos)
    if pr.get("body"):
        analisar_bytes(f"PR #{numero} corpo", pr["body"].encode("utf-8"), alertas, avisos)

    # Commits individuais
    commits = json.loads(rodar(["gh", "api", "--paginate", f"repos/{repo}/pulls/{numero}/commits"], texto=True))
    shas_pr = {c["sha"] for c in commits}
    arquivos_intermediarios = set()
    renomeados_puros = set()
    print(f"\nCommits ({len(commits)}):")
    for idx, c in enumerate(commits, 1):
        sha = c["sha"]
        det = json.loads(rodar(["gh", "api", f"repos/{repo}/commits/{sha}"], texto=True))
        parents = [p["sha"] for p in det.get("parents", [])]
        if len(parents) > 1:
            avisos.append(f"Commit {sha[:10]}: é commit de merge ({len(parents)} pais)")
        pais_externos = [p for p in parents if p not in shas_pr]
        anc_info = [f"{p[:10]}(em origin/main={verificar_ancestral_main(p)})" for p in pais_externos]
        for p in pais_externos:
            if verificar_ancestral_main(p).startswith("NÃO"):
                avisos.append(f"Commit {sha[:10]}: pai {p[:10]} não é ancestral de origin/main")

        ver = det.get("commit", {}).get("verification") or {}
        assinado = ver.get("verified", False)
        autor_c = det["commit"]["author"]
        committer_c = det["commit"]["committer"]
        msg = det["commit"]["message"]
        print(f"  {idx}. {sha[:10]} | assinado={assinado} ({ver.get('reason')}) | pais_base={anc_info or 'interno'}")
        print(f"     autor={autor_c['name']} <{autor_c['email']}> | committer={committer_c['name']} <{committer_c['email']}>")
        print(f"     msg={msg.splitlines()[0]!r}")
        analisar_bytes(f"Commit {sha[:10]} mensagem", msg.encode("utf-8"), alertas, avisos)

        for fl in det.get("files", []):
            fname = fl["filename"]
            arquivos_intermediarios.add(fname)
            if fl.get("previous_filename"):
                arquivos_intermediarios.add(fl["previous_filename"])
                if fl.get("status") == "renamed" and fl.get("additions") == 0 and fl.get("deletions") == 0:
                    renomeados_puros.add(fl["previous_filename"])
            print(f"     - {fname} ({fl['status']} +{fl['additions']}/-{fl['deletions']}"
                  + (f", de {fl['previous_filename']}" if fl.get("previous_filename") else "") + ")")
            if eh_sensivel(fname):
                alertas.append(f"Commit {sha[:10]} toca caminho sensível: {fname}")

    # Arquivos finais do PR
    arquivos_pr = json.loads(rodar(["gh", "api", "--paginate", f"repos/{repo}/pulls/{numero}/files"], texto=True))
    nomes_finais = {f["filename"] for f in arquivos_pr}
    ocultos = sorted(arquivos_intermediarios - nomes_finais)
    # Ignora nomes antigos que apenas foram renomeados sem alterar conteúdo
    anteriores_finais = {f.get("previous_filename") for f in arquivos_pr if f.get("previous_filename")} | renomeados_puros
    ocultos_reais = [a for a in ocultos if a not in anteriores_finais]
    if ocultos_reais:
        avisos.append(f"Arquivos tocados em commits intermediários e ausentes no estado final: {ocultos_reais}")

    # Diff bruto
    print("\nDiff e blobs:")
    diff_bytes = rodar(["gh", "pr", "diff", str(numero), "--repo", repo], texto=False)
    linhas_add_por_arquivo = parsear_diff(diff_bytes, alertas, avisos)

    for fl in arquivos_pr:
        fname = fl["filename"]
        status = fl["status"]
        eh_trad = fname.startswith("docs/translations/") and fname.endswith(".md")
        if eh_sensivel(fname):
            alertas.append(f"PR #{numero} altera caminho sensível: {fname} ({status})")

        if status == "added":
            # Baixa blob bruto exato do head do PR para conferir BOM, NUL, CRLF, UTF-8 e sha256
            enc = urllib.parse.quote(fname, safe="/")
            try:
                blob = rodar(
                    ["gh", "api", "-H", "Accept: application/vnd.github.raw",
                     f"repos/{repo}/contents/{enc}?ref={head_sha}"],
                    texto=False,
                )
                analisar_bytes(f"Blob novo {fname}", blob, alertas, avisos, verificar_traducao=eh_trad)
            except RuntimeError as exc:
                avisos.append(f"Não foi possível baixar blob bruto de {fname} ({exc}); analisando linhas do diff")
                add_bytes = ("\n".join(linhas_add_por_arquivo.get(fname, [])) + "\n").encode("utf-8")
                analisar_bytes(f"Diff adicionado {fname}", add_bytes, alertas, avisos, verificar_traducao=eh_trad)
        elif status in ("modified", "renamed"):
            add_lines = linhas_add_por_arquivo.get(fname, [])
            if add_lines:
                add_bytes = ("\n".join(add_lines) + "\n").encode("utf-8")
                analisar_bytes(f"Linhas adicionadas em {fname}", add_bytes, alertas, avisos, verificar_traducao=eh_trad)
            else:
                print(f"  [{fname}] status={status} sem linhas adicionadas")
        else:
            print(f"  [{fname}] status={status}")

    print("\n--- Resumo determinístico ---")
    print(f"Alertas ({len(alertas)}):")
    for a in alertas:
        print(f"  [ALERTA] {a}")
    print(f"Avisos ({len(avisos)}):")
    for av in avisos:
        print(f"  [AVISO]  {av}")
    if not alertas and not avisos:
        print("  Nenhum alerta ou aviso.")

    return len(alertas)


def main():
    parser = argparse.ArgumentParser(description="Audita PRs do GitHub byte a byte (somente leitura).")
    parser.add_argument("prs", nargs="+", help="Número(s) do(s) PR(s), com ou sem #.")
    parser.add_argument("--repo", help="Repositório no formato dono/nome (padrão: detectado via gh).")
    args = parser.parse_args()

    try:
        repo = args.repo or detectar_repo()
    except RuntimeError as exc:
        print(f"Erro ao identificar repositório: {exc}", file=sys.stderr)
        sys.exit(2)

    total_alertas = 0
    for item in args.prs:
        num = item.lstrip("#")
        if not num.isdigit():
            print(f"Número de PR inválido: {item}", file=sys.stderr)
            sys.exit(2)
        try:
            total_alertas += auditar_pr(repo, int(num))
        except RuntimeError as exc:
            print(f"Erro ao auditar PR #{num}: {exc}", file=sys.stderr)
            sys.exit(2)

    sys.exit(1 if total_alertas > 0 else 0)


if __name__ == "__main__":
    main()
