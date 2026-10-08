import type { Locale } from "../i18n";
import type { StoryKey } from "../app/story_calibration";

type Copy = {
  introTitle: string; introBody: string; begin: string; skipAll: string;
  questions: Record<StoryKey, string>;
  placeholder: string; save: string; skip: string; unknown: string; later: string;
  summaryTitle: string; summaryBody: string; emptySummary: string; enter: string;
  settingsTitle: string; settingsBody: string; edit: string; cancel: string; remove: string;
  removeConfirm: string; saved: string; error: string;
  labels: Record<StoryKey, string>;
};

export const onboardingCopy: Record<Locale, Copy> = {
  "zh-CN": {
    introTitle: "从你的经历，慢慢认识你。",
    introBody: "你的经历、想法、信念和变化，会成为理解的起点。接下来的四个故事邀请都可以跳过，或说不知道。留下的内容保存在本机，你随时可以修改或删除。",
    begin: "从一个问题开始", skipAll: "先不说，直接进入",
    questions: {
      decision: "回想一件你曾经认真纠结过的决定。当时你在权衡什么，最后为什么那样选？现在回头看，你还会做同样的选择吗？",
      uncertainty: "有没有一件事，最后的发展和你原来想的很不一样？当时你怎么理解、怎么应对，后来有没有改变看法？",
      belief: "有没有一个你后来越来越相信的观点或原则，它明显改变过你看事情或做决定的方式？以前的你又是怎么想的？",
      misunderstood: "有没有什么关于你的事情，别人只看你的行为时容易理解错？他们怎么理解，你自己又怎么看？",
    },
    placeholder: "用你自己的话写就好……", save: "留下这段话", skip: "跳过这一个", unknown: "我不知道", later: "稍后再说",
    summaryTitle: "关于我的起点", summaryBody: "这些初步观察只根据你刚才说的话整理。它们可能还不完整，你可以随时查看原话、修改回答。",
    emptySummary: "你没有留下需要总结的内容。以后仍可以在设置里补充。", enter: "进入 NOUS",
    settingsTitle: "关于我的起点", settingsBody: "查看、修改或删除你最初分享的回答。修改后，NOUS 会以你最新的话为准。",
    edit: "修改", cancel: "取消", remove: "删除", removeConfirm: "删除这道问题的全部历史回答", saved: "已保存。", error: "这次更改未能保存，原内容没有被声称已更改。",
    labels: { decision: "一次重要决定", uncertainty: "面对意外", belief: "逐渐认同的观点", misunderstood: "不希望被怎样误解" },
  },
  en: {
    introTitle: "Getting to know you, through your life.",
    introBody: "Your experiences, thoughts, beliefs and changes are the starting point. Each of these four story invitations is optional; you can skip or say you do not know. Your words stay on this device, yours to revise or delete.",
    begin: "Start with one question", skipAll: "Go straight in",
    questions: {
      decision: "Think of a decision you seriously wrestled with. What were you weighing, why did you choose as you did, and would you make the same choice now?",
      uncertainty: "Was there a situation that turned out very differently from what you expected? How did you understand and respond to it, and did your view later change?",
      belief: "Is there a view or principle you have come to believe more strongly that changed how you see things or make decisions? What did you think before?",
      misunderstood: "Is there something about you that people often get wrong when they see only your actions? How do they read it, and how do you see it?",
    },
    placeholder: "Write in your own words…", save: "Keep these words", skip: "Skip this one", unknown: "I don't know", later: "Maybe later",
    summaryTitle: "My starting point", summaryBody: "These first observations come only from what you just shared. They may be incomplete; you can revisit your words and change an answer anytime.",
    emptySummary: "You did not leave anything to summarize. You can add context later in Settings.", enter: "Enter NOUS",
    settingsTitle: "My starting point", settingsBody: "Review, revise, or delete what you first shared. NOUS uses your latest words after a change.",
    edit: "Edit", cancel: "Cancel", remove: "Delete", removeConfirm: "Delete every saved version of this answer", saved: "Saved.", error: "This change could not be saved. The earlier content was not claimed changed.",
    labels: { decision: "An important decision", uncertainty: "An unexpected outcome", belief: "A view you came to hold", misunderstood: "How you wish to be understood" },
  },
};
