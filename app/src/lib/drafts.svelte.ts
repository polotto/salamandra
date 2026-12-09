// Rascunhos das telas de configuração. Ficam fora dos componentes para não
// sumirem quando o usuário troca de aba antes de salvar.
import type { CustomActions, KeyboardConfig } from "./types";

class Draft<T> {
  /** Como está salvo no disco. */
  saved = $state<T | null>(null);
  /** Como está na tela. */
  draft = $state<T | null>(null);
}

export const drafts = {
  keyboard: new Draft<KeyboardConfig>(),
  actions: new Draft<CustomActions>(),
};
