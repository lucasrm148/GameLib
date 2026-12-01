import { invoke } from "@tauri-apps/api/core";
import type {
  CreateLocalGameInput,
  GameDetails,
  GameListFilter,
  GameSummary,
  Installation,
  PlaySession,
  UpdateGameInput,
} from "./types";

export async function listGames(filter?: GameListFilter): Promise<GameSummary[]> {
  return invoke<GameSummary[]>("list_games", { filter: filter ?? null });
}

export async function getGameDetails(gameId: string): Promise<GameDetails> {
  return invoke<GameDetails>("get_game_details", { gameId });
}

export async function createLocalGame(input: CreateLocalGameInput): Promise<GameDetails> {
  return invoke<GameDetails>("create_local_game", { input });
}

export async function updateGame(input: UpdateGameInput): Promise<GameDetails> {
  return invoke<GameDetails>("update_game", { input });
}

export async function deleteGame(gameId: string): Promise<void> {
  return invoke<void>("delete_game", { gameId });
}

export async function verifyInstallation(installationId: string): Promise<Installation> {
  return invoke<Installation>("verify_installation", { installationId });
}

export async function openInstallFolder(installationId: string): Promise<void> {
  return invoke<void>("open_install_folder", { installationId });
}

export async function launchGame(
  gameId: string,
  installationId?: string | null,
): Promise<PlaySession> {
  return invoke<PlaySession>("launch_game", {
    gameId,
    installationId: installationId ?? null,
  });
}
