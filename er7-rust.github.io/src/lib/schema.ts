/**
 * Schema.org JSON-LD entity and FAQ builders for er7-rust.github.io.
 *
 * Every version, link, and factual statement is derived from `site.ts` or the
 * crate specifications so structured data stays in lockstep with visible page
 * content.
 */

import { links, versions } from '#lib/site.js';

const siteUrl = 'https://er7-rust.github.io/';
const maintainerId = `${siteUrl}#maintainer`;

const licenseUrls = [
  'https://spdx.org/licenses/MIT.html',
  'https://spdx.org/licenses/Apache-2.0.html',
  'https://spdx.org/licenses/BSD-3-Clause.html',
  'https://spdx.org/licenses/GPL-2.0-only.html',
  'https://spdx.org/licenses/GPL-3.0-only.html',
  'https://spdx.org/licenses/OGL-UK-3.0.html',
  'https://spdx.org/licenses/CC-BY-SA-4.0.html'
] as const;

type CrateKey = keyof typeof versions;

const crateMetadata: Record<
  CrateKey,
  { description: string; codeRepository: string; url: string }
> = {
  er7: {
    description:
      'Parse, query, edit, and write HL7® v2 messages in the ER7 pipe-hat encoding, with a byte-for-byte round trip and no third-party dependencies by default.',
    codeRepository: `${links.repository}/tree/main/er7`,
    url: `${siteUrl}`
  },
  'er7-redact': {
    description:
      'Remove patient detail from HL7 v2 ER7 messages without changing message shape, using a policy of HL7 paths and actions, stable pseudonyms, and an audit report.',
    codeRepository: `${links.repository}/tree/main/er7-redact`,
    url: `${siteUrl}er7-redact/`
  },
  'serde-er7': {
    description:
      'Serialize and deserialize ER7 (HL7 v2 pipe-hat encoding) message trees with Serde so messages can flow through JSON, YAML, or any other Serde data format.',
    codeRepository: `${links.repository}/tree/main/serde-er7`,
    url: `${siteUrl}serde-er7/`
  }
};

function maintainerEntity(): Record<string, unknown> {
  return {
    '@type': 'Person',
    '@id': maintainerId,
    name: 'Joel Parker Henderson',
    url: 'https://github.com/joelparkerhenderson',
    sameAs: [
      'https://orcid.org/0009-0000-4681-282X',
      'https://github.com/joelparkerhenderson'
    ]
  };
}

function softwareSourceCodeEntity(name: CrateKey): Record<string, unknown> {
  const meta = crateMetadata[name];
  return {
    '@type': 'SoftwareSourceCode',
    '@id': `${siteUrl}#${name}`,
    name,
    version: versions[name],
    description: meta.description,
    url: meta.url,
    codeRepository: meta.codeRepository,
    programmingLanguage: 'Rust',
    runtimePlatform: 'Rust (edition 2024, MSRV 1.98)',
    isAccessibleForFree: true,
    license: [...licenseUrls],
    author: { '@id': maintainerId }
  };
}

/** Serialize a Schema.org object as an inline JSON-LD `<script>` tag. */
export function jsonLdScript(data: Record<string, unknown>): string {
  return `<script type="application/ld+json">${JSON.stringify(data).replace(/</g, '\\u003c')}</script>`;
}

/** Structured data for the home page: WebSite, maintainer Person, and the crates. */
export function homeJsonLd(): Record<string, unknown> {
  return {
    '@context': 'https://schema.org',
    '@graph': [
      {
        '@type': 'WebSite',
        '@id': `${siteUrl}#website`,
        name: 'er7',
        url: siteUrl,
        description:
          'Public documentation for er7, er7-core, er7-redact, serde-er7, er7-cli, and er7-fake — Rust crates for HL7 v2 messages in the ER7 pipe-hat encoding.',
        publisher: { '@id': maintainerId }
      },
      maintainerEntity(),
      softwareSourceCodeEntity('er7'),
      softwareSourceCodeEntity('er7-redact'),
      softwareSourceCodeEntity('serde-er7')
    ]
  };
}

/** Structured data for a single published crate page. */
export function crateJsonLd(name: CrateKey): Record<string, unknown> {
  return {
    '@context': 'https://schema.org',
    ...softwareSourceCodeEntity(name),
    author: maintainerEntity()
  };
}

export type FaqItem = {
  question: string;
  answer: string;
};

/**
 * Official FAQ items rendered visibly on `/about/` and emitted verbatim as
 * Schema.org `FAQPage` JSON-LD so visible text and markup stay identical.
 * Derived from `er7-core/docs/faq/index.md`, `er7-redact/docs/faq/index.md`, and
 * `serde-er7/docs/faq/index.md`.
 */
export const aboutFaqItems: FaqItem[] = [
  {
    question: 'What is ER7?',
    answer:
      'ER7 (also called pipe-hat encoding, after | and ^) is the original text encoding for HL7 v2 messages: pipe-delimited, positional, and compact. It is defined in chapter 2 of every HL7 v2 release.'
  },
  {
    question: 'Does er7 have any runtime dependencies?',
    answer:
      'By default, only er7-core, which holds the logic and has no dependencies; the test the_crate_has_no_runtime_dependencies enforces that. Each optional feature of er7 adds one more crate of this family. er7-redact depends only on er7-core, and serde-er7 depends only on serde and er7-core.'
  },
  {
    question: 'How are absent, empty, and explicit null fields kept apart?',
    answer:
      'An absent field was never sent, an empty field (||) is present with no value, and an explicit null ("") instructs a receiver to clear its stored value. er7 keeps all three distinct; callers should check is_null() rather than inferring null from an empty decoded string.'
  },
  {
    question: 'Do these crates validate HL7 v2 messages or include a segment dictionary?',
    answer:
      'No. They implement the ER7 encoding layer only, with no version-specific segment definitions, data-type dictionaries, code tables, or conformance validation. Version-specific HL7 v2.5 dictionary conversion lives in separate sibling crates.'
  },
  {
    question: 'Is a message redacted by er7-redact guaranteed to be compliant or safe to share?',
    answer:
      'No. er7-redact is a starting point, not a compliance certification. It removes values named by a policy while preserving message shape and reports every changed position, and pseudonyms use FNV-1a and are explicitly not a cryptographic primitive. Whether output identifies anyone remains the deployer’s judgement.'
  },
  {
    question: 'Under which licenses are the crates available?',
    answer:
      'All the crates are multi-licensed under MIT, Apache-2.0, BSD-3-Clause, GPL-2.0-only, GPL-3.0-only, OGL-UK-3.0, or CC-BY-SA-4.0, at the recipient’s option.'
  }
];

/** Structured data for `/about/`: `er7` entity and matching `FAQPage`. */
export function aboutJsonLd(): Record<string, unknown> {
  return {
    '@context': 'https://schema.org',
    '@graph': [
      maintainerEntity(),
      softwareSourceCodeEntity('er7'),
      {
        '@type': 'FAQPage',
        '@id': `${siteUrl}about/#faq`,
        mainEntity: aboutFaqItems.map((item) => ({
          '@type': 'Question',
          name: item.question,
          acceptedAnswer: {
            '@type': 'Answer',
            text: item.answer
          }
        }))
      }
    ]
  };
}
