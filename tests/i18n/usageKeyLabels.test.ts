import { describe, expect, it } from "vitest";
import en from "@/i18n/locales/en.json";
import zh from "@/i18n/locales/zh.json";

const locales = {
  en,
  zh,
};

type Lang = keyof typeof locales;

const EXPECTED_LEFT: Record<Lang, string> = {
  en: "Key left {{value}}",
  zh: "Key 剩余 {{value}}",
};

const EXPECTED_FULL: Record<Lang, string> = {
  en: "Remaining limit {{value}}",
  zh: "剩余额度 {{value}}",
};

const EXPECTED_USED: Record<Lang, string> = {
  en: "Used {{value}}",
  zh: "已用 {{value}}",
};

describe("OpenRouter key limit locale labels", () => {
  it("defines short main labels and full tooltip labels in every supported locale", () => {
    for (const lang of Object.keys(locales) as Lang[]) {
      const quota = locales[lang].quota;
      expect(quota.remainingLimit, lang + " remainingLimit").toBe(
        EXPECTED_LEFT[lang],
      );
      expect(quota.remainingLimitFull, lang + " remainingLimitFull").toBe(
        EXPECTED_FULL[lang],
      );
      expect(quota.usedAmount, lang + " usedAmount").toBe(EXPECTED_USED[lang]);

      for (const key of [
        "remainingLimit",
        "remainingLimitFull",
        "usedAmount",
      ] as const) {
        expect(quota[key], lang + " " + key).toContain("{{value}}");
      }

      expect(quota.remainingLimit).not.toBe(quota.balance);
      expect(quota.remainingLimitFull).not.toBe(quota.balance);
    }
  });
});
