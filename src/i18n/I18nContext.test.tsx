import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { I18nProvider, useI18n } from "./I18nContext";

function LocaleProbe() {
  const { locale, setLocale, t } = useI18n();
  return (
    <div>
      <span data-testid="locale">{locale}</span>
      <span data-testid="label">{t("library.addGame")}</span>
      <button type="button" onClick={() => setLocale("pt-BR")}>
        Switch PT
      </button>
      <button type="button" onClick={() => setLocale("en-US")}>
        Switch EN
      </button>
    </div>
  );
}

describe("I18nContext", () => {
  it("switches translations between en-US and pt-BR", () => {
    window.localStorage.setItem("gaming-organization.locale", "en-US");
    render(
      <I18nProvider>
        <LocaleProbe />
      </I18nProvider>,
    );

    expect(screen.getByTestId("label")).toHaveTextContent("Add Game");

    fireEvent.click(screen.getByText("Switch PT"));
    expect(screen.getByTestId("locale")).toHaveTextContent("pt-BR");
    expect(screen.getByTestId("label")).toHaveTextContent("Adicionar Jogo");
  });
});
