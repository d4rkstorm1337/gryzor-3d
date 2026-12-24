#!/usr/bin/env python3
"""Publie GRYZOR 3D — JUNGLE STRIKE sur GitHub (dépôt privé par défaut, créé si besoin).

Utilisation typique (depuis la racine du projet) :
    python3 tools/publish_github.py
    python3 tools/publish_github.py --release          # + release GitHub avec AppImage Linux et zip Windows
    python3 tools/publish_github.py --repo gryzor-3d --make-public
    GITHUB_TOKEN=ghp_xxx python3 tools/publish_github.py --non-interactive
    python3 tools/publish_github.py --dry-run          # test local sans réseau ni token

IMPORTANT : GitHub n'accepte PLUS le mot de passe du compte pour Git ni pour son API.
Le script demande donc un « Personal Access Token » (PAT), saisi en caché (saisie
invisible, rien ne s'affiche), ou lu depuis la variable d'environnement
GITHUB_TOKEN / GH_TOKEN. Ne colle jamais ton mot de passe GitHub dans un script
ou dans le chat.

Token classique recommandé : Settings > Developer settings > Personal access tokens >
Tokens (classic) > Generate new token (classic), cocher la case « repo ».
Alternative fine-grained : Contents (Read and write) + Administration (Read and write)
sur « All repositories » (ou au minimum sur ce dépôt s'il existe déjà).

Le token n'est jamais affiché, n'est pas écrit sur disque, n'apparaît pas dans les
arguments des processus git (il est transmis via Git AskPass et une variable
d'environnement temporaire).
"""
from __future__ import annotations

import argparse
import getpass
import hashlib
import json
import os
import stat
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

API = "https://api.github.com"
UPLOADS = "https://uploads.github.com"
DEFAULT_OWNER = "d4rkstorm1337"
DEFAULT_REPO = "gryzor-3d"
USER_AGENT = "gryzor-3d-publisher/1.0"


def die(msg: str) -> "NoReturn":
    print(f"\n[ERREUR] {msg}", file=sys.stderr)
    sys.exit(1)


def info(msg: str) -> None:
    print(f"[publish] {msg}")


def run(cmd: list[str], cwd: Path, env: dict | None = None, check: bool = True, capture: bool = False):
    proc = subprocess.run(
        cmd,
        cwd=str(cwd),
        env=env,
        text=True,
        capture_output=capture,
    )
    if check and proc.returncode != 0:
        out = ""
        if capture:
            out = (proc.stdout or "") + (proc.stderr or "")
        die(f"La commande a échoué ({proc.returncode}) : {' '.join(cmd)}\n{out.strip()}")
    return proc


def git_out(args: list[str], cwd: Path) -> str:
    return run(["git", *args], cwd, capture=True).stdout.strip()


def api_request(method: str, path: str, token: str, payload: dict | None = None) -> tuple[int, dict | str]:
    url = API + path
    data = json.dumps(payload).encode("utf-8") if payload is not None else None
    req = urllib.request.Request(url, data=data, method=method)
    req.add_header("Authorization", f"Bearer {token}")
    req.add_header("Accept", "application/vnd.github+json")
    req.add_header("X-GitHub-Api-Version", "2022-11-28")
    req.add_header("User-Agent", USER_AGENT)
    if data is not None:
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req, timeout=25) as resp:
            body = resp.read().decode("utf-8", errors="replace")
            try:
                return resp.status, json.loads(body) if body else {}
            except json.JSONDecodeError:
                return resp.status, body
    except urllib.error.HTTPError as exc:
        body = exc.read().decode("utf-8", errors="replace")
        try:
            parsed = json.loads(body)
            message = parsed.get("message", body)
        except json.JSONDecodeError:
            message = body
        return exc.code, message
    except urllib.error.URLError as exc:
        die(f"Impossible de joindre l'API GitHub : {exc.reason}")


def read_token(non_interactive: bool) -> str:
    env_token = (os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN") or "").strip()
    if env_token:
        return env_token
    if non_interactive or not sys.stdin.isatty():
        die(
            "Aucun token trouvé. Définis GITHUB_TOKEN (ou GH_TOKEN) ou lance le script "
            "dans un terminal interactif pour la saisie masquée."
        )
    print(
        "\nCe script a besoin d'un Personal Access Token GitHub (PAT), PAS de ton mot de passe.\n"
        "Crée-le ici : https://github.com/settings/tokens/new?scopes=repo&description=GRYZOR-3D\n"
        "  -> Tokens (classic), cocher « repo », puis copier le token (ghp_...).\n"
    )
    token = getpass.getpass("Token GitHub (saisie invisible) : ").strip()
    if not token:
        die("Token vide.")
    return token


def check_git_identity(root: Path, owner: str, non_interactive: bool) -> None:
    name = run(["git", "config", "user.name"], root, check=False, capture=True).stdout.strip()
    email = run(["git", "config", "user.email"], root, check=False, capture=True).stdout.strip()
    if not name:
        info(f"Configuration locale de git user.name = {owner}")
        run(["git", "config", "user.name", owner], root)
    if not email:
        info(f"Configuration locale de git user.email = {owner}@users.noreply.github.com")
        run(["git", "config", "user.email", f"{owner}@users.noreply.github.com"], root)
    _ = non_interactive


def ensure_git_repo(root: Path) -> None:
    inside = run(["git", "rev-parse", "--is-inside-work-tree"], root, check=False, capture=True)
    if inside.returncode != 0:
        info("Initialisation du dépôt git local (branche main)")
        run(["git", "init", "-b", "main"], root)
    branch = run(["git", "rev-parse", "--abbrev-ref", "HEAD"], root, check=False, capture=True).stdout.strip()
    if branch in ("", "HEAD"):
        # Dépôt tout neuf : s'assurer qu'on est sur main
        run(["git", "checkout", "-b", "main"], root, check=False, capture=True)
    elif branch != "main":
        exists = run(["git", "show-ref", "--verify", "--quiet", "refs/heads/main"], root, check=False, capture=True)
        if exists.returncode != 0:
            info(f"Renommage de la branche locale {branch} -> main")
            run(["git", "branch", "-m", "main"], root)
        else:
            die(
                f"Tu es sur la branche « {branch} » et une branche « main » existe déjà. "
                "Place-toi sur main (git checkout main) puis relance."
            )


def commit_if_dirty(root: Path, owner: str, message: str, no_commit: bool) -> None:
    status = git_out(["status", "--porcelain"], root)
    if not status:
        info("Arbre de travail propre, rien à commiter.")
        return
    if no_commit:
        die(
            "Des modifications ne sont pas commitées. Commit-les d'abord ou relance sans --no-commit.\n"
            + status
        )
    changed = status.splitlines()
    info(f"{len(changed)} fichier(s) modifié(s) -> commit automatique")
    run(["git", "add", "-A"], root)
    res = run(["git", "commit", "-m", message], root, check=False, capture=True)
    if res.returncode != 0:
        out = (res.stdout or "") + (res.stderr or "")
        if "nothing to commit" in out:
            info("Rien à commiter.")
        else:
            die(f"Échec du commit :\n{out.strip()}")
    else:
        info("Commit créé.")


def ensure_remote(root: Path, url: str) -> None:
    existing = run(["git", "remote", "get-url", "origin"], root, check=False, capture=True)
    if existing.returncode != 0:
        run(["git", "remote", "add", "origin", url], root)
        info(f"Remote origin ajouté : {url}")
    else:
        old = existing.stdout.strip()
        if old != url:
            run(["git", "remote", "set-url", "origin", url], root)
            info(f"Remote origin mis à jour : {url}")
        else:
            info(f"Remote origin déjà configuré : {url}")


def make_askpass() -> Path:
    """Crée un petit script AskPass temporaire qui lit le token dans $GITHUB_TOKEN."""
    fd, path = tempfile.mkstemp(prefix="git-askpass-", suffix=".sh", text=True)
    with os.fdopen(fd, "w") as f:
        f.write(
            "#!/bin/sh\n"
            'case "$1" in\n'
            "  *Username*|*username*|*Nom*) printf '%s\\n' 'x-access-token' ;;\n"
            "  *) printf '%s\\n' \"$GITHUB_TOKEN\" ;;\n"
            "esac\n"
        )
    os.chmod(path, stat.S_IRUSR | stat.S_IWUSR | stat.S_IXUSR)
    return Path(path)


def push_with_token(root: Path, token: str) -> None:
    askpass = make_askpass()
    env = os.environ.copy()
    env["GITHUB_TOKEN"] = token
    env["GIT_ASKPASS"] = str(askpass)
    env["GIT_TERMINAL_PROMPT"] = "0"
    try:
        info("Push de la branche main vers GitHub...")
        proc = subprocess.run(
            ["git", "-c", "credential.helper=", "push", "-u", "origin", "main"],
            cwd=str(root),
            env=env,
            text=True,
            capture_output=True,
        )
        out = ((proc.stdout or "") + (proc.stderr or "")).replace(token, "***")
        if proc.returncode != 0:
            print(out, file=sys.stderr)
            if "non-fast-forward" in out or "fetch first" in out or "rejected" in out:
                die(
                    "Le dépôt distant contient déjà des commits (README, licence, etc.). "
                    "Le script ne force pas le push. Options : créer un dépôt vide, ou faire "
                    "`git pull --rebase origin main` puis relancer."
                )
            if "Authentication failed" in out or "could not read Username" in out or "403" in out:
                die(
                    "Authentification refusée par GitHub. Vérifie que le token est valide, "
                    "non expiré, et qu'il a bien accès en écriture au dépôt."
                )
            die("Échec du push.")
        if out.strip():
            print(out.strip())
        info("Push réussi.")
    finally:
        try:
            askpass.unlink()
        except OSError:
            pass


def sha256_of(file: Path) -> str:
    h = hashlib.sha256()
    with open(file, "rb") as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b""):
            h.update(chunk)
    return h.hexdigest()


def upload_release_asset(owner: str, repo: str, release_id: int, file: Path, token: str) -> None:
    """Envoie un fichier comme asset de release (remplace l'ancien asset de même nom s'il existe)."""
    name = file.name
    st, data = api_request("GET", f"/repos/{owner}/{repo}/releases/{release_id}/assets", token)
    if st == 200 and isinstance(data, list):
        for a in data:
            if isinstance(a, dict) and a.get("name") == name:
                info(f"suppression de l'ancien asset {name}...")
                api_request("DELETE", f"/repos/{owner}/{repo}/releases/assets/{a['id']}", token)
    size = file.stat().st_size
    info(f"upload de {name} ({size / 1024 / 1024:.1f} Mo)...")
    req = urllib.request.Request(
        f"{UPLOADS}/repos/{owner}/{repo}/releases/{release_id}/assets?name={name}",
        data=file.read_bytes(),
        method="POST",
    )
    req.add_header("Authorization", f"Bearer {token}")
    req.add_header("Accept", "application/vnd.github+json")
    req.add_header("X-GitHub-Api-Version", "2022-11-28")
    req.add_header("User-Agent", USER_AGENT)
    req.add_header("Content-Type", "application/octet-stream")
    try:
        with urllib.request.urlopen(req, timeout=600) as r:
            data = json.loads(r.read().decode("utf-8"))
            info(f"asset en ligne : {data.get('browser_download_url')}")
    except urllib.error.HTTPError as e:
        die(f"upload asset HTTP {e.code}: {e.read().decode('utf-8', 'replace')[:500]}")


def release_assets(root: Path) -> list[Path]:
    dist = root / "dist"
    return [dist / "GRYZOR-3D-x86_64.AppImage", dist / "GRYZOR-3D-windows-x64.zip"]


def release_body(assets: list[Path]) -> str:
    hashes = "\n".join(f"- `{a.name}` : `{sha256_of(a)}`" for a in assets)
    return (
        "## GRYZOR 3D — JUNGLE STRIKE v0.1.0\n\n"
        "Run & gun 3D hommage à **Gryzor / Contra** (Amstrad CPC 6128, 1987), écrit en **Rust** avec **Bevy 0.20.1** "
        "(wgpu 30 / Vulkan).\n\n"
        "### Téléchargements\n"
        "- **Linux x86_64** : `GRYZOR-3D-x86_64.AppImage` (≈ 65 Mo) — `chmod +x GRYZOR-3D-x86_64.AppImage && ./GRYZOR-3D-x86_64.AppImage` "
        "(si FUSE est absent : `--appimage-extract-and-run`).\n"
        "- **Windows x64** : `GRYZOR-3D-windows-x64.zip` (≈ 60 Mo) — dézipper puis lancer `GRYZOR-3D.exe` "
        "(garder le dossier `assets/` à côté de l'exe ; CRT lié statiquement, aucun runtime VC++ à installer).\n\n"
        "### Contenu\n"
        "- **Rasterisation HQ par défaut** : TAA, SSAO, ombres cascadées, bloom HDR, tonemapping TonyMcMapface.\n"
        "- **Ray tracing temps réel Bevy Solari** (bascule à chaud **F1** ou `--rt`, budgets `--quality low|medium|high|ultra`) : ReSTIR, éclairage global, "
        "ombres/reflets raytracés, objets émissifs.\n"
        "- 4 secteurs (jungle, pont de corde, ruines, gouffre & cascade), 5 armes (fusil, M, S, L, R), soldats, tourelles, drones, pods, "
        "boss **Mécha Marais-9** en 2 phases.\n"
        "- Écran titre avec bouton **ABOUT · CRACKTRO** (F2) : cracktro animée (starfield, barres raster, logo, sine scrollers, diapositives).\n"
        "- **Mode cheat F8** : invincibilité, vies infinies, cadence ×2, dégâts +1.\n"
        "- 53 modèles 3D générés sous Blender 5.2, 19 textures et 18 sons synthétisés : **100 % procédural, aucun asset externe**.\n"
        "- Commandes : ZQSD/WASD/flèches, Espace saut, X tir, P pause, F1 RT/raster, F2 cracktro, F8 cheat.\n\n"
        "### Vérifications\n"
        "- `cargo test` : 10/10.\n"
        "- AppImage testée (extraction, résolution des assets, rendu raster HQ, capture 1280×720).\n"
        "- Exe Windows testé sous **Wine 11.19** (Vulkan NVIDIA, RTX 3070) : lancement, assets, capture 1280×720 ; non testé sur Windows natif.\n"
        "- Performances mesurées sur RTX 3070 en 1080p : ≈ 101 IPS en RT `medium`, ≈ 60 IPS en RT `high`, ≈ 300 IPS en raster ; "
        "≈ 60–72 IPS en raster 8K hors-écran.\n\n"
        "### SHA-256\n"
        f"{hashes}\n\n"
        "Construit avec `tools/build_appimage.sh` et `tools/build_windows.sh`. Hommage non commercial, sans affiliation avec Konami. "
        "Greetz à la scène démo.\n"
    )


def publish_release(owner: str, repo: str, token: str, root: Path, tag: str, name: str) -> None:
    assets = release_assets(root)
    for a in assets:
        if not a.is_file():
            die(f"Asset manquant : {a}\nLance d'abord tools/build_appimage.sh et tools/build_windows.sh.")
    body = release_body(assets)
    st, rel = api_request("GET", f"/repos/{owner}/{repo}/releases/tags/{tag}", token)
    if st == 200 and isinstance(rel, dict):
        info(f"release {tag} existante : {rel.get('html_url')} (mise à jour du titre/notes)")
        st2, rel2 = api_request("PATCH", f"/repos/{owner}/{repo}/releases/{rel['id']}", token, {"name": name, "body": body})
        if st2 == 200 and isinstance(rel2, dict):
            rel = rel2
    elif st == 404:
        info(f"création de la release {tag}...")
        st2, rel = api_request(
            "POST",
            f"/repos/{owner}/{repo}/releases",
            token,
            {"tag_name": tag, "target_commitish": "main", "name": name, "body": body, "draft": False, "prerelease": False},
        )
        if st2 not in (200, 201) or not isinstance(rel, dict):
            die(f"création release HTTP {st2}: {rel}")
        info(f"release créée : {rel.get('html_url')}")
    else:
        die(f"lecture release HTTP {st}: {rel}")
    for a in assets:
        upload_release_asset(owner, repo, int(rel["id"]), a, token)
    info(f"release publiée : {rel.get('html_url')}")


def main() -> None:
    parser = argparse.ArgumentParser(
        description="Créer (si besoin) un dépôt GitHub privé et y pousser le projet avec git."
    )
    parser.add_argument("--owner", default=DEFAULT_OWNER, help=f"Compte GitHub cible (défaut : {DEFAULT_OWNER})")
    parser.add_argument("--repo", default=DEFAULT_REPO, help=f"Nom du dépôt (défaut : {DEFAULT_REPO})")
    parser.add_argument(
        "--project",
        default=str(Path(__file__).resolve().parent.parent),
        help="Chemin du projet Git local (défaut : racine du projet, parent de tools/).",
    )
    parser.add_argument(
        "--description",
        default="GRYZOR 3D - JUNGLE STRIKE : run & gun 3D hommage à Gryzor/Contra, en Rust + Bevy 0.20 (wgpu/Vulkan), rasterisation HQ + ray tracing Solari, 53 modèles Blender, cracktro, mode cheat F8",
    )
    parser.add_argument(
        "--make-private",
        action="store_true",
        help="Si le dépôt existe déjà et est PUBLIC, tente de le repasser en privé (admin requis).",
    )
    parser.add_argument(
        "--make-public",
        action="store_true",
        help="Dépôt public : crée le dépôt public, ou tente de passer un dépôt privé existant en public (admin requis).",
    )
    parser.add_argument(
        "--no-commit",
        action="store_true",
        help="Ne pas commiter automatiquement les modifications locales (échoue s'il y en a).",
    )
    parser.add_argument(
        "--commit-message",
        default="GRYZOR 3D - JUNGLE STRIKE : jeu complet (Rust/Bevy 0.20, raster HQ + RT Solari, cracktro, cheat F8)",
        help="Message du commit automatique si des modifications sont présentes.",
    )
    parser.add_argument(
        "--non-interactive",
        action="store_true",
        help="N'ouvre pas de prompt ; exige GITHUB_TOKEN / GH_TOKEN dans l'environnement.",
    )
    parser.add_argument("--dry-run", action="store_true", help="Montre ce qui serait fait sans appeler GitHub ni pousser.")
    parser.add_argument(
        "--release",
        action="store_true",
        help="Après le push, crée/metta à jour une release GitHub (tag --tag) et y joint les paquets de dist/ (AppImage Linux + zip Windows).",
    )
    parser.add_argument("--tag", default="v0.1.0", help="Tag de la release (défaut : v0.1.0).")
    parser.add_argument(
        "--release-name",
        default="GRYZOR 3D — JUNGLE STRIKE v0.1.0 — Linux AppImage + Windows x64",
        help="Titre de la release GitHub.",
    )
    args = parser.parse_args()

    owner = args.owner.strip()
    repo = args.repo.strip()
    if not owner or not repo or "/" in repo or " " in repo:
        die("Nom de compte ou de dépôt invalide.")

    root = Path(args.project).expanduser().resolve()
    info(f"Projet : {root}")
    info(f"Cible  : https://github.com/{owner}/{repo} (privé)")

    ensure_git_repo(root)
    check_git_identity(root, owner, args.non_interactive)

    if args.dry_run:
        info("dry-run : vérification git uniquement, aucun appel réseau.")
        commit_if_dirty(root, owner, args.commit_message, args.no_commit)
        remote_url = f"https://github.com/{owner}/{repo}.git"
        info(f"dry-run : remote qui serait configuré -> {remote_url}")
        info("dry-run : dépôt privé créé/vérifié via API GitHub puis git push -u origin main")
        if args.release:
            info(f"dry-run : release {args.tag} « {args.release_name} » avec les assets :")
            for a in release_assets(root):
                if a.is_file():
                    info(f"dry-run :   - {a.relative_to(root)} ({a.stat().st_size / 1024 / 1024:.1f} Mo, sha256 {sha256_of(a)[:16]}…)")
                else:
                    info(f"dry-run :   - MANQUANT {a.relative_to(root)} (lancer tools/build_appimage.sh et tools/build_windows.sh)")
        return

    token = read_token(args.non_interactive)

    # 1) Authentification
    status, data = api_request("GET", "/user", token)
    if status == 401:
        die(
            "Token refusé (401). Vérifie qu'il s'agit bien d'un Personal Access Token valide "
            "(pas ton mot de passe de compte : GitHub ne l'accepte plus pour l'API/Git)."
        )
    if status != 200 or not isinstance(data, dict):
        die(f"Impossible de vérifier le token (HTTP {status}) : {data}")
    login = data.get("login", "")
    info(f"Authentifié sur GitHub en tant que : {login}")
    if login.lower() != owner.lower():
        die(
            f"Le token appartient au compte « {login} », pas à « {owner} ». "
            f"Utilise --owner {login} ou un token du bon compte."
        )

    # 2) Dépôt privé : existant ou à créer
    remote_url = f"https://github.com/{owner}/{repo}.git"
    status, data = api_request("GET", f"/repos/{owner}/{repo}", token)
    if status == 200 and isinstance(data, dict):
        is_private = bool(data.get("private", False))
        if is_private and args.make_public:
            info("Dépôt existant PRIVÉ -> passage en public...")
            st2, res2 = api_request("PATCH", f"/repos/{owner}/{repo}", token, {"private": False})
            if st2 != 200:
                die(
                    f"Impossible de passer le dépôt en public (HTTP {st2}) : {res2}\n"
                    "Il faut un token avec les droits d'administration sur ce dépôt."
                )
            info("Dépôt passé en public.")
        elif is_private:
            info(f"Dépôt privé existant trouvé : {data.get('html_url', remote_url)}")
        elif args.make_private:
            info("Dépôt existant PUBLIC -> passage en privé...")
            st2, res2 = api_request("PATCH", f"/repos/{owner}/{repo}", token, {"private": True})
            if st2 != 200:
                die(
                    f"Impossible de passer le dépôt en privé (HTTP {st2}) : {res2}\n"
                    "Il faut un token avec les droits d'administration sur ce dépôt."
                )
            info("Dépôt passé en privé.")
        elif args.make_public:
            info(f"Dépôt déjà public : {data.get('html_url', remote_url)}")
        else:
            die(
                f"Le dépôt {owner}/{repo} existe déjà mais il est PUBLIC. "
                "Par sécurité le script ne le modifie pas sans confirmation : relance avec "
                "--make-private (token admin requis) ou choisis un autre nom avec --repo."
            )
    elif status == 404:
        info(f"Création du dépôt privé {owner}/{repo}...")
        payload = {
            "name": repo,
            "private": True,
            "description": args.description,
            "auto_init": False,
            "has_issues": True,
            "has_wiki": False,
        }
        st2, res2 = api_request("POST", "/user/repos", token, payload)
        if st2 not in (200, 201):
            hint = ""
            if st2 in (403, 404):
                hint = (
                    "\nLe token n'a pas les droits de création de dépôt. Utilise un token "
                    "classique avec la case « repo » cochée, ou crée le dépôt privé vide à la main "
                    "sur https://github.com/new puis relance ce script."
                )
            die(f"Création du dépôt impossible (HTTP {st2}) : {res2}{hint}")
        info(f"Dépôt privé créé : {res2.get('html_url', remote_url)}")
    elif status == 403:
        die(f"Accès refusé par l'API (403) : {data}\nVérifie les droits du token.")
    else:
        die(f"Réponse inattendue de l'API GitHub (HTTP {status}) : {data}")

    # 3) Git local : commit éventuel, remote, push
    commit_if_dirty(root, owner, args.commit_message, args.no_commit)
    ensure_remote(root, remote_url)
    push_with_token(root, token)
    if args.release:
        publish_release(owner, repo, token, root, args.tag.strip(), args.release_name)
    print(f"\nTerminé ! Dépôt : https://github.com/{owner}/{repo}")


if __name__ == "__main__":
    main()
