/// <reference types="node" />

import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";

import { StructuredCapture } from "../src/components/StructuredCapture";
import { getMessages } from "../src/i18n";

const root = dirname(dirname(fileURLToPath(import.meta.url)));
const source = (path: string) => readFileSync(join(root, path), "utf8");

describe("product experience hierarchy", () => {
  it("starts with one natural input and states the current capability in both languages", () => {
    for (const locale of ["en", "zh-CN"] as const) {
      const messages = getMessages(locale);
      const markup = renderToStaticMarkup(createElement(StructuredCapture, { messages }));
      expect(markup.match(/<textarea\b/g)).toHaveLength(1);
      expect(markup).toContain(messages.capture.composeTitle.replace(/'/g, "&#x27;"));
      expect(markup).toContain(messages.capture.composeBody);
      expect(markup).toContain(messages.capture.temporaryNote);
      expect(markup).not.toContain("capture-fields");
      const withHistoryLink = renderToStaticMarkup(createElement(StructuredCapture, {
        messages,
        onOpenSaved: () => {},
      }));
      expect(withHistoryLink).toContain(messages.capture.openSaved);
    }
    expect(getMessages("en").capture.capabilityNote).toContain("saved first");
    expect(getMessages("zh-CN").capture.capabilityNote).toContain("先保存");
    expect(getMessages("en").capture.capabilityNote).toContain("experimental local understanding");
    expect(getMessages("zh-CN").capture.capabilityNote).toContain("实验性本地理解");
    expect(getMessages("en").capture.capabilityNote).toContain("not provide general answers");
    expect(getMessages("zh-CN").capture.capabilityNote).toContain("不提供通用问答");
    expect(getMessages("en").capture.temporaryNote).toContain("Typing does not save anything");
    expect(getMessages("zh-CN").capture.temporaryNote).toContain("输入时不会保存");
  });

  it("keeps capture, traces, Self, and settings in one shell with advanced tools reachable", () => {
    const app = source("src/app/App.tsx");
    const en = getMessages("en");
    const zh = getMessages("zh-CN");
    expect(Object.keys(en.navigation)).toEqual(["label", "today", "self"]);
    expect(Object.keys(zh.navigation)).toEqual(Object.keys(en.navigation));
    expect(Object.keys(zh.product.self)).toEqual(Object.keys(en.product.self));
    expect(app).toContain('useState<ProductArea>("home")');
    expect(app).toContain('className="space-region"');
    expect(app).toContain('hidden={area !== "home"}');
    expect(app).toContain('className="ambient-canvas"');
    expect(app).toContain('onOpenSaved={openSavedFromToday}');
    expect(app).toContain('<details className="self-home__advanced">');
    for (const panel of ["saved", "data", "comparison", "candidate"]) {
      expect(app).toContain(`onClick={() => onOpen("${panel}")}`);
    }
    expect(app).not.toContain("messages.navigation.candidate");
    expect(app).not.toContain("messages.navigation.comparison");
  });

  it("retains reviewed-save choices as explicitly opened optional details", () => {
    const capture = source("src/components/StructuredCapture.tsx");
    expect(capture).toContain('setPhase("review")');
    expect(capture).toContain('submitExperienceEntry(id, rawInput)');
    expect(capture).toContain('className="capture-advanced"');
    expect(capture).toContain('className="capture-fields"');
    expect(capture.match(/<details>/g)).toHaveLength(3);
    expect(capture).toContain("copy.reviewIntro");
    expect(capture.match(/saveStructuredCapture\(/g)).toHaveLength(1);
  });
});
