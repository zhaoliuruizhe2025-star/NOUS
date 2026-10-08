import { describe, expect, it } from "vitest";

import { buildSaveRequest, type CaptureDraft } from "../src/app/capture";
import { getMessages } from "../src/i18n";

describe("reviewed structured source choices", () => {
  it("defaults each saved detail to the reviewed turn and allows an independent detail", () => {
    const source = { id: "turn-a", submittedAtMs: 11, text: "  Exact 原文 😊\n" };
    const draft: CaptureDraft = {
      context: "A meeting",
      contextUsesCurrentSource: true,
      observations: [
        { key: "one", text: "The room was quiet", useCurrentSource: true },
        { key: "two", text: "A separate detail", useCurrentSource: false },
      ],
      thoughts: [{ key: "three", text: "I felt exposed" }],
    };
    let id = 0;
    const request = buildSaveRequest(draft, () => `record-${++id}`, source);
    expect(request.situation?.sources).toEqual([source]);
    expect(request.observations[0].sources).toEqual([source]);
    expect(request.observations[1].sources).toEqual([]);
    expect(request.thoughts[0].sources).toEqual([source]);
    expect(JSON.stringify(request)).not.toMatch(/reviewed|author|authority|mechanism|confidence/i);
  });

  it("keeps English and Chinese source, deletion, and legacy meanings aligned", () => {
    const en = getMessages("en");
    const zh = getMessages("zh-CN");
    expect(Object.keys(en.history.provenance)).toEqual(Object.keys(zh.history.provenance));
    expect(en.capture.provenanceExplanation).toContain("not proof");
    expect(zh.capture.provenanceExplanation).toContain("不证明");
    expect(en.history.provenance.notRecorded).toContain("did not record");
    expect(zh.history.provenance.notRecorded).toContain("没有记录");
    expect(en.history.provenance.noDesignatedSource).toContain("without linking");
    expect(zh.history.provenance.noDesignatedSource).toContain("没有关联");
    expect(en.history.provenance.deletedSource).toContain("no longer keeps its words or a way to reopen");
    expect(zh.history.provenance.deletedSource).toContain("不再保留它的原话，也无法从这里重新打开");
    expect(en.correction.sourceMeaning).toContain("Earlier sources are not copied");
    expect(zh.correction.sourceMeaning).toContain("先前的来源不会自动复制");
    expect(en.portability.exportExplanation).toContain("designated message sources");
    expect(zh.portability.exportExplanation).toContain("指定的消息来源");
  });
});
