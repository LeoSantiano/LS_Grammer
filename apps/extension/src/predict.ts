// Word prediction: completes the word at the caret, entirely on this device.
//
// Candidates come from (1) words the writer already used in this field, (2) their personal words
// and (3) a built-in list of common written English, roughly in order of frequency. Words taken
// from the field are offered only if the engine's dictionary knows them, so a typo the writer made
// earlier is never suggested back to them.

const COMMON = `
about would there their which could people other because think after first these thing something
should through before always really little where never years still another without things around
going every between under found great while those might being right since again different place
three today world question questions however someone everything anything nothing everyone together
already important against during actually probably system school company program problem problems
family government business information interest following example service services country become
include including within public available possible working others yourself looking forward thanks
thank sincerely regards please meeting meetings tomorrow yesterday morning afternoon evening tonight
weekend monday tuesday wednesday thursday friday saturday sunday january february march april june
july august september october november december schedule scheduled attached attachment regarding
request requested response respond received receive review reviewed update updated updates confirm
confirmed confirmation discuss discussed discussion conversation appreciate appreciated opportunity
opportunities experience experienced understand understanding understood definitely especially
unfortunately immediately necessary recommend recommended recommendation responsible relationship
performance additional customer customers project projects proposal process product products provide
provided providing support supported team teams manager management development application
applications technology technical community environment university education research results report
reports quarter deadline deadlines priority priorities progress planning planned budget contract
client clients partner partners invoice payment payments account accounts details detailed document
documents documentation presentation feedback suggestion suggestions improve improvement quality
answer answers explain explained explanation solution solutions issue issues concern concerns change
changes changed decision decisions consider considered considering continue continued follow further
future current currently recently recent previous previously original originally certainly completely
exactly generally usually typically particularly particular basically finally clearly simply quickly
easily directly personally honestly hopefully absolutely obviously apparently interesting interested
beautiful wonderful excellent amazing difficult similar special specific general several various
certain simple single separate complete correct comfortable everybody somebody anybody whatever
whenever wherever whether although though either neither almost enough instead perhaps rather quite
sometimes maybe beyond below above across along among behind beside toward towards himself herself
itself ourselves themselves myself thought thinking believe believed feeling feelings remember forgot
forget learned learning started starting finished finishing worked happened happening becoming became
brought bought caught taught written writing spoken speaking talked talking walking running called
calling asked asking told telling showed showing shown given giving taken taking making keeping
leaving meant meaning seemed turned turning moved moving needed wanted trying helped helping played
playing living reading watched watching waiting waited stopped opened opening closed closing person
children friends friend parents mother father brother sister husband house office building market
money price prices health medical doctor hospital patient patients history story stories picture
pictures music movie video videos website email emails message messages phone number address minute
minutes hours second seconds moment period month months weeks year century level group groups member
members students student teacher teachers class classes course courses lesson lessons chapter section
article articles paper papers letter letters language languages english words sentence sentences
paragraph grammar spelling punctuation writer writers editor
`.trim().split(/\s+/);

const RANK = new Map<string, number>();
COMMON.forEach((w, i) => { if (!RANK.has(w)) RANK.set(w, i); });

export interface Dictionary { knowsWord(word: string): boolean }

export function complete(dict: Dictionary, prefix: string, words: string[], personalWords: string[]): string | null {
  const p = prefix.toLowerCase();
  if (p.length < 2 || !/^[a-z][a-z']*$/.test(p)) return null;
  const shown = new Map<string, string>(); // lowercase -> the form to show ("Writiq" keeps its capital)
  const scores = new Map<string, number>();
  const add = (w: string, score: number) => {
    const lw = w.toLowerCase();
    if (lw.length < p.length + 2 || !lw.startsWith(p)) return;
    scores.set(lw, (scores.get(lw) ?? 0) + score);
    if (!shown.has(lw) || w !== lw) shown.set(lw, w);
  };
  const personal = new Set(personalWords.map((w) => w.toLowerCase()));
  for (const w of personalWords) add(w, 6);
  for (const w of words) add(w, 3);
  for (const [w, i] of RANK) if (w.startsWith(p)) add(w, 1 + 2 * (1 - i / RANK.size));

  let best: string | null = null;
  let bestScore = 0;
  for (const [w, score] of scores) {
    if (score < bestScore || (score === bestScore && best && w.length >= best.length)) continue;
    if (!RANK.has(w) && !personal.has(w) && !dict.knowsWord(w)) continue;
    best = w;
    bestScore = score;
  }
  if (!best) return null;
  let word = shown.get(best) ?? best;
  if (prefix[0] === prefix[0].toUpperCase()) word = word[0].toUpperCase() + word.slice(1);
  return prefix + word.slice(prefix.length);
}
