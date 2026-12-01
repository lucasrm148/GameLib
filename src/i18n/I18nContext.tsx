import { createContext, useCallback, useContext, useMemo, useState } from "react";
import enUS from "./en-US.json";
import ptBR from "./pt-BR.json";

export type Locale = "en-US" | "pt-BR";
export type TranslationKey = keyof typeof enUS;

const dictionaries: Record<Locale, Record<TranslationKey, string>> = {
  "en-US": enUS,
  "pt-BR": ptBR,
};

const STORAGE_KEY = "gaming-organization.locale";

function resolveInitialLocale(): Locale {
  try {
    const saved = window.localStorage.getItem(STORAGE_KEY);
    if (saved === "en-US" || saved === "pt-BR") {
      return saved;
    }
  } catch {
    // Ignore storage errors in restricted environments
  }

  if (typeof navigator !== "undefined" && navigator.language.toLowerCase().startsWith("pt")) {
    return "pt-BR";
  }
  return "en-US";
}

interface I18nContextValue {
  locale: Locale;
  setLocale: (locale: Locale) => void;
  t: (key: TranslationKey, params?: Record<string, string | number>) => string;
}

const I18nContext = createContext<I18nContextValue | null>(null);

export function I18nProvider({ children }: { children: React.ReactNode }) {
  const [locale, setLocaleState] = useState<Locale>(resolveInitialLocale);

  const setLocale = useCallback((next: Locale) => {
    setLocaleState(next);
    try {
      window.localStorage.setItem(STORAGE_KEY, next);
    } catch {
      // Ignore storage write errors
    }
  }, []);

  const t = useCallback(
    (key: TranslationKey, params?: Record<string, string | number>): string => {
      const template = dictionaries[locale][key] ?? dictionaries["en-US"][key] ?? key;
      if (!params) {
        return template;
      }
      return Object.entries(params).reduce(
        (acc, [paramKey, paramValue]) => acc.split(`{${paramKey}}`).join(String(paramValue)),
        template,
      );
    },
    [locale],
  );

  const value = useMemo(() => ({ locale, setLocale, t }), [locale, setLocale, t]);

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nContextValue {
  const ctx = useContext(I18nContext);
  if (!ctx) {
    throw new Error("useI18n must be used within an I18nProvider");
  }
  return ctx;
}
