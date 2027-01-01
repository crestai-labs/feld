import Link from "@docusaurus/Link";
import useDocusaurusContext from "@docusaurus/useDocusaurusContext";
import Heading from "@theme/Heading";
import Layout from "@theme/Layout";

const menus = [
  { title: "Quickstart", to: "/guide/quickstart", text: "Attach your Claude Code, start an Agent, send a Message, and run a Job." },
  { title: "Concepts", to: "/spec/concepts/glossary", text: "What Feld is made of, and how it works inside." },
  { title: "Guides", to: "/guide/actors", text: "Declare Actors, exchange Messages, run Jobs on a Schedule, and use the Web UI and the Python SDK." },
  { title: "Operations", to: "/guide/daemon", text: "Run the daemon, sign in, upgrade, and see what Feld stores." },
  { title: "CLI", to: "/guide/cli", text: "Every feld command, its options, and its output." },
  { title: "API", to: "/guide/daemon-api", text: "The HTTP API of the daemon." },
];

export default function Home() {
  const { siteConfig } = useDocusaurusContext();
  return (
    <Layout description={siteConfig.tagline}>
      <main className="container home">
        <Heading as="h1">Feld documentation</Heading>
        <p className="home-lead">
          Feld is a harness-agnostic Agent Loop Control Plane. It keeps every Session of your coding agents visible, and
          supports coordination between agents and control by humans.
        </p>
        <Link className="button button--primary button--lg" to="/guide/quickstart">
          Get started
        </Link>
        <div className="home-menus">
          {menus.map(({ title, to, text }) => (
            <Link key={title} className="home-menu" to={to}>
              <Heading as="h2">{title}</Heading>
              <p>{text}</p>
            </Link>
          ))}
        </div>
      </main>
    </Layout>
  );
}
