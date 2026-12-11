// Types mirroring crates/writiq-engine (serde camelCase). Offsets are UTF-16 code units.

export type Variety = 'en-US' | 'en-GB' | 'en-CA' | 'en-AU' | 'en-IN';
export type Audience = 'local' | 'global';
export type Markup = 'plain' | 'markdown';
export type Strictness = 'relaxed' | 'balanced' | 'thorough';
export type Category = 'correctness' | 'clarity' | 'style' | 'audience';

export interface EngineConfig {
  variety: Variety;
  audience: Audience;
  markup: Markup;
  strictness: Strictness;
  disabledRules: string[];
  enabledRules: string[];
  disabledCategories: Category[];
  personalWords: string[];
  respectOtherLanguages: boolean;
}

export interface Issue {
  id: string;
  start: number;
  end: number;
  category: Category;
  kind: string;
  rule: string;
  title: string;
  message: string;
  explanation?: string;
  original: string;
  replacements: string[];
  priority: number;
}

export interface CheckResult {
  issues: Issue[];
  foreignSpans: { start: number; end: number }[];
  varietyHint?: Variety;
  elapsedMicros: number;
}

export interface WordCount { word: string; count: number }

export interface Insights {
  words: number;
  characters: number;
  charactersNoSpaces: number;
  sentences: number;
  paragraphs: number;
  readingMinutes: number;
  speakingMinutes: number;
  avgSentenceWords: number;
  longestSentenceWords: number;
  readingEase: number;
  gradeLevel: number;
  readabilityLabel: string;
  passiveRatio: number;
  passiveSentences: number;
  hedges: WordCount[];
  politeness: number;
  exclamations: number;
  contractions: number;
  formality: number;
  vocabularyVariety: number;
  repeatedWords: WordCount[];
}

export interface RuleDescription {
  id: string;
  category: Category;
  title: string;
  description: string;
  enabledByDefault: boolean;
}

export type Tone =
  | 'professional' | 'friendly' | 'confident' | 'polite' | 'persuasive'
  | 'empathetic' | 'casual' | 'formal' | 'neutral';

export type Task =
  | { type: 'fix' }
  | { type: 'improve' }
  | { type: 'paraphrase' }
  | { type: 'tone'; tone: Tone }
  | { type: 'shorten' }
  | { type: 'expand' }
  | { type: 'simplify' }
  | { type: 'summarize'; style?: 'bullets' | 'paragraph' | 'oneLine' }
  | { type: 'translate'; language: string }
  | { type: 'toEnglish' }
  | { type: 'custom'; instruction: string }
  | { type: 'explain' };

export type FactMode = 'strict' | 'summary' | 'expand' | 'translate';

export interface Prompt {
  system: string;
  user: string;
  temperature: number;
  topP: number;
  topK: number;
  repeatPenalty: number;
  maxTokens: number;
  factMode: FactMode;
}

export interface Fact { kind: 'number' | 'date' | 'link' | 'email' | 'handle' | 'name' | 'quote' | 'code'; text: string }

export interface FactReport {
  missing: Fact[];
  added: Fact[];
  negationChanged: boolean;
  ok: boolean;
}

export type Segment =
  | { kind: 'same'; text: string }
  | { kind: 'change'; id: number; old: string; new: string };

export interface Chunk { start: number; end: number; has_text: boolean }

export const DEFAULT_CONFIG: EngineConfig = {
  variety: 'en-US',
  audience: 'local',
  markup: 'plain',
  strictness: 'balanced',
  disabledRules: [],
  enabledRules: [],
  disabledCategories: [],
  personalWords: [],
  respectOtherLanguages: true,
};

export const VARIETIES: { code: Variety; label: string; region: string }[] = [
  { code: 'en-US', label: 'American English', region: 'United States' },
  { code: 'en-GB', label: 'British English', region: 'United Kingdom' },
  { code: 'en-IN', label: 'Indian English', region: 'India' },
  { code: 'en-CA', label: 'Canadian English', region: 'Canada' },
  { code: 'en-AU', label: 'Australian English', region: 'Australia' },
];

export const TASK_LABELS: Record<Task['type'], string> = {
  fix: 'Fix grammar',
  improve: 'Improve',
  paraphrase: 'Paraphrase',
  tone: 'Change tone',
  shorten: 'Shorten',
  expand: 'Expand',
  simplify: 'Simplify',
  summarize: 'Summarize',
  translate: 'Translate',
  toEnglish: 'Write in English',
  custom: 'Your instruction',
  explain: 'Explain mistakes',
};
