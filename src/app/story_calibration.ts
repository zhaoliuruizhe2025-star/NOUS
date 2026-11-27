import { invokeSourceWrite } from "./native_interaction";
import { invoke } from '@tauri-apps/api/core';
export const storyKeys = ['decision','uncertainty','belief','misunderstood'] as const;
export type StoryKey = typeof storyKeys[number];
export interface StoryAnswer { questionKey:StoryKey;sourceId:string;text:string;revision:number;supersedesSourceId:string|null }
export interface StoryWorkspace { onboardingVersion:3;status:'PENDING'|'IN_PROGRESS'|'COMPLETED'|'SKIPPED';currentQuestion:number;revision:number;answers:StoryAnswer[];sourceIds:string[];summaryAuthority:'EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY';independentEvidence:false;offerOnly?:boolean }
export const loadStoryCalibration=()=>invoke<StoryWorkspace>('load_story_calibration');
export const beginStoryCalibration=()=>invokeSourceWrite<StoryWorkspace>('begin_story_calibration');
export const saveStoryAnswer=(questionKey:StoryKey,text:string)=>invokeSourceWrite<StoryWorkspace>('save_story_answer',{request:{questionKey,sourceId:crypto.randomUUID(),text}});
export const advanceStoryQuestion=(questionKey:StoryKey,outcome:'SKIPPED'|'UNKNOWN')=>invokeSourceWrite<StoryWorkspace>('advance_story_question',{request:{questionKey,outcome}});
export const finishStoryCalibration=(outcome:'COMPLETED'|'SKIPPED')=>invokeSourceWrite<StoryWorkspace>('finish_story_calibration',{request:{outcome}});
export const deleteStoryAnswer=(questionKey:StoryKey)=>invokeSourceWrite<StoryWorkspace>('delete_story_answer',{request:{questionKey}});
export const emptyStoryPreview=():StoryWorkspace=>({onboardingVersion:3,status:'PENDING',currentQuestion:0,revision:0,answers:[],sourceIds:[],summaryAuthority:'EXPLICIT_USER_ONBOARDING_CONTEXT_ONLY',independentEvidence:false});
export const needsStoryCalibration=(workspace:StoryWorkspace,preview:'first'|'returning'|null=null)=>preview==='first'||(preview!=='returning'&&!workspace.offerOnly&&(workspace.status==='PENDING'||workspace.status==='IN_PROGRESS'));
