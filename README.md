# victory-3060

**A fork of VIctory-NVIDIA that optimizes the game for less powerful PCs: CPUs and GPUs that
are not the latest generation.** The reference machine is a GeForce RTX 3060 (12 GB) with an
Intel Core i7-11700K and 32 GB of RAM.

It is a fork of [trustno1-coder/VIctory-NVIDIA](https://github.com/trustno1-coder/VIctory-NVIDIA)
(itself built on [Marvisak/VIctory](https://github.com/Marvisak/VIctory) and readmet3xt-lab's
foxhound), which runs the Xbox Series build of GTA VI on a Windows PC with an NVIDIA card.
Upstream is developed and measured mostly on current hardware (RTX 40/50, recent Ryzen X3D).
Here every change was kept only when a measured run on the RTX 3060 / i7-11700K showed it
helps, with the same picture.

Nothing from the game is in this repository or its releases. You need your own copy of the
game files. See [docs/asset-policy.md](docs/asset-policy.md).

## Where it stands (RTX 3060 12 GB, i7-11700K, Series S profile, no DLSS, no frame generation)

Medians of a replayed route (the same recorded inputs every run, from a new game), frames per
second:

| Build | Opening cutscene | Prison cell | Lowest 5 s in the cutscene |
| --- | --- | --- | --- |
| VIctory-NVIDIA v2026.11.29.01 (built from the tag), best flags for this card | 26.6 | 16.2-17.7 | 0.1-3.6 |
| **victory-3060** | **31.8-32.5** | **22.6-23.2** | **17.2-17.5** |

Two alternating runs of each build, each with its own cache folder and warmed up first (the
release still stalls on a few pipelines it makes in those runs, which weighs on its lowest
seconds). Run-to-run noise is about ±1.5 fps.

**Goal: 30 fps with no drop below 25 at 720p (Series S scene, 1080p output), cutscenes
included, without frame generation.** It is not there yet:

- In cutscenes the card is 83-97% busy (measured with Nsight GPU Trace): the drops to
  12-17 fps (it varies from run to run) are GPU work spread over hundreds of the game's passes.
- In the cell and while walking the limit is the CPU side of the layer (preparing
  submissions, copies of title memory).
- Outside the prison, with 6,000-11,000 draws a frame, it falls to 15-20 fps and lower.

This is why it is public: **help is welcome**, especially from other RTX 30 / 12 GB owners.

## How to play

1. Download the latest release and unpack it anywhere.
2. Run `Play-3060.cmd "path\to\game_scarlett_master.exe"`.

The launcher starts the game at **low integrity**, so it cannot write to the game's files or
anywhere outside `%USERPROFILE%\AppData\LocalLow\victory-nv`, where VIctory keeps its caches,
saves and logs. The first start compiles shaders and is slow; the next ones are not.

Tip: set **Shader Cache Size = Unlimited** in the NVIDIA Control Panel. The driver's default
limit evicts this game's compiled shaders, and they are compiled again at the next start.

The release `victory.exe` is not signed. You can build it yourself instead:
`cargo build --release -p victory` (see [docs/README-VIctory-NVIDIA.md](docs/README-VIctory-NVIDIA.md)).

## What is different from VIctory-NVIDIA

The preset and every switch in it, with the measurements behind each one, are in
**[docs/victory-3060.md](docs/victory-3060.md)**. In short:

- the title's own temporal pass instead of FidelityFX (FSR 4 costs ~3.4 ms on this card);
- leaner passes for the indirect-light stand-in, reused within a frame;
- the shader translator's simple float forms on NVIDIA (`VICTORY_FLOAT_FAST`), +6-8%;
- title stores into guarded memory done beside the guard instead of a fault each;
- the water's tiled light left out (dark blocks under water on 32-lane cards, issue #739);
- texture and CPU-preparation work from community pull requests that are not in upstream
  `main` today (#814, #850, #961).

## How to help

- **Test it** on your card and open an issue with: GPU, CPU, Windows version, and the
  frame-rate lines from the play log in `%USERPROFILE%\AppData\LocalLow\victory-nv\logs`.
- **Pull requests** are welcome. Please measure them: the same scene, alternating runs with
  and without the change (run-to-run noise here is about ±1.5 fps).
- Never attach game files, extracted assets or anything derived from them.

## Credits and license

All the work of VIctory, foxhound and VIctory-NVIDIA and their many contributors (see the git
history and [docs/README-VIctory-NVIDIA.md](docs/README-VIctory-NVIDIA.md)). Pull requests
merged here: #42, #458, #814 (henriazz10), #850 (t90), #961 (CLHelper), #1114 and #1268.

GPL-3.0, as upstream: see [LICENSE](LICENSE). Not affiliated with Rockstar Games, Take-Two
Interactive or Microsoft.
