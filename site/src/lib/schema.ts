// JSON-LD for each page, linked by @id. See https://schema.org.
import { absolute, BLOG, product, SITE, type Faq, type PageDates } from './site';

export type Node = Record<string, unknown>;

export interface Crumb {
  name: string;
  path: string;
}

const ORG = `${SITE}/#organization`;
const WEBSITE = `${SITE}/#website`;
const SOFTWARE = `${SITE}/#software`;

const organization: Node = {
  '@type': 'Organization',
  '@id': ORG,
  name: product.name,
  legalName: product.company,
  description: product.oneLiner,
  url: `${SITE}/`,
  logo: { '@type': 'ImageObject', url: `${SITE}/icon-512.png`, width: 512, height: 512 },
  email: product.email,
  contactPoint: { '@type': 'ContactPoint', contactType: 'customer support', email: product.email },
  sameAs: [product.repo, product.imageUrl],
};

const website: Node = {
  '@type': 'WebSite',
  '@id': WEBSITE,
  url: `${SITE}/`,
  name: product.name,
  description: product.oneLiner,
  inLanguage: 'en',
  publisher: { '@id': ORG },
  hasPart: { '@type': 'Blog', '@id': `${BLOG}#blog`, url: BLOG },
};

export function software(): Node {
  return {
    '@type': 'SoftwareApplication',
    '@id': SOFTWARE,
    name: product.name,
    description: product.description,
    url: `${SITE}/`,
    applicationCategory: 'BusinessApplication',
    applicationSubCategory: product.category,
    operatingSystem: 'Linux',
    softwareVersion: product.version,
    datePublished: product.firstRelease,
    downloadUrl: product.releases,
    installUrl: `${SITE}/docs/install/`,
    featureList: product.features,
    license: product.licenseUrl,
    isAccessibleForFree: true,
    publisher: { '@id': ORG },
    offers: {
      '@type': 'Offer',
      price: product.price,
      priceCurrency: product.currency,
      availability: 'https://schema.org/InStock',
      url: `${SITE}/docs/install/`,
    },
  };
}

export function webPage(path: string, name: string, description: string, modified?: string, type = 'WebPage'): Node {
  return {
    '@type': type,
    '@id': `${absolute(path)}#webpage`,
    url: absolute(path),
    name,
    description,
    inLanguage: 'en',
    isPartOf: { '@id': WEBSITE },
    ...(modified && { dateModified: modified }),
    ...(path !== '/' && { breadcrumb: { '@id': `${absolute(path)}#breadcrumb` } }),
  };
}

export function article(path: string, headline: string, description: string, dates: Partial<PageDates>, type = 'Article'): Node {
  return {
    '@type': type,
    '@id': `${absolute(path)}#article`,
    headline,
    description,
    ...(dates.published && { datePublished: dates.published }),
    ...(dates.updated && { dateModified: dates.updated }),
    image: absolute(ogPath(path)),
    author: { '@id': ORG },
    publisher: { '@id': ORG },
    about: { '@id': SOFTWARE },
    mainEntityOfPage: { '@id': `${absolute(path)}#webpage` },
  };
}

export function faqPage(path: string, faqs: Faq[]): Node {
  return {
    '@type': 'FAQPage',
    '@id': `${absolute(path)}#faq`,
    mainEntity: faqs.map((f) => ({ '@type': 'Question', name: f.q, acceptedAnswer: { '@type': 'Answer', text: f.a } })),
  };
}

/** A free tool that runs in the browser. */
export function webApplication(path: string, name: string, description: string): Node {
  return {
    '@type': 'WebApplication',
    '@id': `${absolute(path)}#tool`,
    name,
    description,
    url: absolute(path),
    applicationCategory: 'FinanceApplication',
    operatingSystem: 'Any',
    browserRequirements: 'JavaScript',
    isAccessibleForFree: true,
    offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    publisher: { '@id': ORG },
  };
}

/** Numbers that we measured. */
export function dataset(path: string, name: string, description: string, measured: string[]): Node {
  return {
    '@type': 'Dataset',
    '@id': `${absolute(path)}#dataset`,
    name,
    description,
    url: absolute(path),
    variableMeasured: measured,
    isAccessibleForFree: true,
    license: product.licenseUrl,
    creator: { '@id': ORG },
  };
}

export function definedTerms(path: string, name: string, terms: { id: string; name: string; text: string }[]): Node {
  const set = `${absolute(path)}#terms`;
  return {
    '@type': 'DefinedTermSet',
    '@id': set,
    name,
    hasDefinedTerm: terms.map((t) => ({ '@type': 'DefinedTerm', '@id': `${absolute(path)}#${t.id}`, name: t.name, description: t.text, inDefinedTermSet: { '@id': set } })),
  };
}

export function breadcrumbs(path: string, trail: Crumb[]): Node {
  return {
    '@type': 'BreadcrumbList',
    '@id': `${absolute(path)}#breadcrumb`,
    itemListElement: [{ name: 'Home', path: '/' }, ...trail].map((c, i) => ({
      '@type': 'ListItem',
      position: i + 1,
      name: c.name,
      item: absolute(c.path),
    })),
  };
}

/** The social image of a page: /og/docs/install.png for /docs/install/. The home page has /og.png. */
export function ogPath(path: string): string {
  return path === '/' ? '/og.png' : `/og${path.replace(/\/$/, '')}.png`;
}

export function graph(nodes: Node[]): string {
  return JSON.stringify({ '@context': 'https://schema.org', '@graph': [organization, website, ...nodes] }).replaceAll('<', '\\u003c');
}
