import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));

export const name = 'antigravity-chrome-devtools-plugin-skills';
export const inject = ['skills'];

export function apply(ctx) {
  let skills = [];
  try {
    skills = JSON.parse(fs.readFileSync(path.join(HERE, 'skills.json'), 'utf8'));
  } catch (error) {
    ctx.logger.warn('antigravity-chrome-devtools-plugin: cannot read skills.json', error);
    return;
  }
  for (const skill of skills) {
    try {
      ctx.skills.register({
        name: skill.name,
        description: skill.description,
        source: 'bundled',
        path: path.join(HERE, skill.path),
        resourceBase: { kind: 'directory', path: path.join(HERE, skill.resourceBase.path) },
        content: skill.content,
      });
    } catch (error) {
      ctx.logger.warn('antigravity-chrome-devtools-plugin: skill "' + skill.name + '" not registered', error);
    }
  }
}
