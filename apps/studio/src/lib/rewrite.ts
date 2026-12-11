// Orchestrates an AI task: prompt → local model → clean-up → fact lock → reviewable diff.
import type { Task, FactReport, Segment, Variety } from '@writiq/engine-wasm';
import { getEngine } from './engine';
import { ai, type ModelInfo } from './ai';

export interface RewriteResult {
  task: Task;
  original: string;
  output: string;
  report: FactReport;
  segments: Segment[];
  replaces: boolean;
}

const CHUNKED: Task['type'][] = ['fix', 'improve', 'paraphrase', 'tone', 'simplify', 'translate', 'toEnglish'];
const CHUNK_CHARS = 1200;

export async function runTask(
  task: Task,
  text: string,
  variety: Variety,
  model: ModelInfo,
  onProgress: (partial: string, done: number, total: number) => void,
): Promise<RewriteResult> {
  const engine = getEngine();
  const replaces = !['explain', 'summarize'].includes(task.type);
  const pieces = CHUNKED.includes(task.type)
    ? await engine.chunks(text, CHUNK_CHARS)
    : [{ start: 0, end: text.length, has_text: true }];
  const total = pieces.filter((p) => p.has_text).length;
  let done = 0;
  let output = '';
  for (const piece of pieces) {
    const part = text.slice(piece.start, piece.end);
    if (!piece.has_text) {
      output += part;
      continue;
    }
    const prompt = await engine.buildPrompt(task, part, variety);
    const rendered = await engine.renderPrompt(model.chatFormat, prompt);
    let streamed = '';
    const raw = await ai.generate(
      rendered,
      {
        temperature: prompt.temperature,
        topP: prompt.topP,
        topK: prompt.topK,
        repeatPenalty: prompt.repeatPenalty,
        maxTokens: prompt.maxTokens,
        stop: model.chatFormat === 'gemma' ? ['<end_of_turn>'] : ['<|im_end|>', '<|im_start|>', '<|endoftext|>'],
      },
      (t) => {
        streamed += t;
        onProgress(output + streamed, done, total);
      },
    );
    output += await engine.cleanOutput(task, part, raw);
    done += 1;
    onProgress(output, done, total);
  }
  const mode = (await engine.buildPrompt(task, 'x', variety)).factMode;
  const report = await engine.factCheck(text, output, mode);
  const segments = replaces ? await engine.diffWords(text, output) : [];
  return { task, original: text, output, report, segments, replaces };
}
