import {
  deriveArgumentHint,
  slugifyName,
  validateArguments,
  type SkillArgument,
} from '@osdlc/skillwright-fields'

slugifyName('My Skill!') // 'my-skill'

const args: SkillArgument[] = [
  { name: 'pr', description: null, required: true, values: null, default: null },
  { name: 'format', description: null, required: false, values: ['md', 'json'], default: 'md' },
]
deriveArgumentHint(args) // '<pr> [format: md|json=md]'
validateArguments(args) // [] — every rule violation, per row, in declaration order
