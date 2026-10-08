import { describe, expect, it } from 'vitest';
import { initialPortraitObservations, portraitObservationText } from '../src/app/initial_portrait';
import { emptyStoryPreview, type StoryKey, type StoryWorkspace } from '../src/app/story_calibration';

const answer=(questionKey:StoryKey,text:string)=>({questionKey,sourceId:`source-${questionKey}`,text,revision:1,supersedesSourceId:null});
const workspace=(answers:StoryWorkspace['answers']):StoryWorkspace=>({...emptyStoryPreview(),status:'COMPLETED',currentQuestion:4,answers});

describe('source-bound initial portrait',()=>{
 it('shows the user-reported shift, reason, response and self/other distinction without personality inference',()=>{
  const result=initialPortraitObservations(workspace([
   answer('decision','我在两份工作间犹豫。最后选了离家近的工作，因为我想留时间照顾家人。'),
   answer('uncertainty','我没想到项目会取消，所以我先问了负责人下一步怎么办。'),
   answer('belief','以前我认为努力应该确保成功，现在我越来越相信努力只能降低风险。'),
   answer('misunderstood','别人以为我沉默就是不在乎，其实我是在想怎么说清楚。')
  ]));
  expect(result.map(item=>item.kind)).toEqual(['decisionReason','reportedResponse','reportedShift','selfOtherDistinction']);
  expect(result.every(item=>item.authority==='PROVISIONAL_SELF_UNDERSTANDING')).toBe(true);
  expect(result.every(item=>item.basis.every(part=>workspace([
   answer('decision','我在两份工作间犹豫。最后选了离家近的工作，因为我想留时间照顾家人。'),
   answer('uncertainty','我没想到项目会取消，所以我先问了负责人下一步怎么办。'),
   answer('belief','以前我认为努力应该确保成功，现在我越来越相信努力只能降低风险。'),
   answer('misunderstood','别人以为我沉默就是不在乎，其实我是在想怎么说清楚。')
  ]).answers.find(a=>a.sourceId===item.sourceId)!.text.includes(part)))).toBe(true);
  expect(result.map(item=>portraitObservationText(item,'zh-CN')).join(' ')).not.toMatch(/人格|焦虑症|已经不焦虑/);
 });
 it('keeps quoted views, hypothetical belief and vague content unknown',()=>{
  expect(initialPortraitObservations(workspace([answer('belief','朋友说努力一定有回报，我也说不清。')]))).toEqual([]);
  expect(initialPortraitObservations(workspace([answer('belief','如果我现在相信努力一定有回报，或许会敢尝试。')]))).toEqual([]);
  expect(initialPortraitObservations(workspace([answer('decision','也许吧，我不知道。')]))).toEqual([]);
 });
 it('does not keep an old projection after an answer revision',()=>{
  const old=workspace([answer('belief','以前我认为努力确保成功，现在我相信努力只能降低风险。')]);
  const revised=workspace([{...old.answers[0],sourceId:'replacement',text:'我不知道自己现在怎么看。',revision:2,supersedesSourceId:'source-belief'}]);
  expect(initialPortraitObservations(old)).toHaveLength(1);
  expect(initialPortraitObservations(revised)).toEqual([]);
 });
 it('does not connect unrelated clauses or project quoted/hypothetical decisions',()=>{
  for(const text of ['如果最后选了留下，因为我想陪家人。','朋友说：“最后选了留下，因为我想陪家人。”','他最后选了留下，因为他想陪家人。','最后选了留下。我又想起另一件事情，因为我想早点回家。']) expect(initialPortraitObservations(workspace([answer('decision',text)]))).toEqual([]);
 });
 it('retains bilingual reported relationships without asserting stable belief',()=>{
  const result=initialPortraitObservations(workspace([answer('belief','I used to believe effort guaranteed success, now I believe it only reduces risk.')]));
  expect(result).toHaveLength(1);expect(portraitObservationText(result[0],'en')).toContain('You described a shift');expect(result[0].authority).toBe('PROVISIONAL_SELF_UNDERSTANDING');
  expect(initialPortraitObservations(workspace([answer('belief','Now I do not believe effort guarantees success.')]))) .toEqual([]);
 });
});
