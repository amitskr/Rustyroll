import type { Series } from "../types";

/**
 * Sample catalog cards for Milestone 1 UI preview & quick Lazy WKWebView tests.
 * Clicking Play opens the Crunchyroll URL inside the lazy macOS WKWebView with
 * a modern Safari User-Agent (for FairPlay/HLS). Milestone 2 will replace these
 * with live Crunchyroll API data in rustyroll-core.
 */
export const CATALOG_SERIES: Series[] = [
  {
    id: "solo-leveling",
    title: "Solo Leveling",
    tagline: "Arise from the lowest rank.",
    synopsis:
      "In a world where hunters battle deadly monsters emerging from mysterious gates, a famously weak E-rank hunter gains a rare system that lets him level up without limits.",
    year: 2024,
    rating: "TV-MA",
    genres: ["Action", "Fantasy", "Adventure"],
    accentColor: "#f47521",
    backdropGradient:
      "linear-gradient(125deg, #0f172a 0%, #1e1b4b 45%, #4c1d95 78%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #1d2750 0%, #3b1d70 60%, #111827 100%)",
    episodeCount: 25,
    crunchyrollUrl: "https://www.crunchyroll.com/series/GDKHZEJ0K/solo-leveling",
    episodes: [
      {
        id: "sl-1",
        number: 1,
        title: "I'm Used to It",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GDKHZEJ0K/solo-leveling",
        progressPercent: 100,
      },
      {
        id: "sl-2",
        number: 2,
        title: "If I Had One More Chance",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GDKHZEJ0K/solo-leveling",
        progressPercent: 62,
      },
      {
        id: "sl-3",
        number: 3,
        title: "It's Like a Game",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GDKHZEJ0K/solo-leveling",
      },
    ],
  },
  {
    id: "frieren",
    title: "Frieren: Beyond Journey's End",
    tagline: "After the adventure ends, a new one begins.",
    synopsis:
      "Following a ten-year quest to defeat the Demon King, elven mage Frieren embarks on a quiet, heartfelt journey to understand mortality and the companions she once took for granted.",
    year: 2023,
    rating: "TV-14",
    genres: ["Adventure", "Drama", "Fantasy"],
    accentColor: "#38bdf8",
    backdropGradient:
      "linear-gradient(125deg, #0b192c 0%, #134e4a 52%, #0c4a6e 82%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #164e63 0%, #0f766e 60%, #0f172a 100%)",
    episodeCount: 28,
    crunchyrollUrl:
      "https://www.crunchyroll.com/series/GG5H5XQX4/frieren-beyond-journeys-end",
    episodes: [
      {
        id: "fr-1",
        number: 1,
        title: "The Journey's End",
        durationLabel: "26m",
        url: "https://www.crunchyroll.com/series/GG5H5XQX4/frieren-beyond-journeys-end",
        progressPercent: 35,
      },
      {
        id: "fr-2",
        number: 2,
        title: "It Didn't Have to Be Magic...",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GG5H5XQX4/frieren-beyond-journeys-end",
      },
    ],
  },
  {
    id: "jujutsu-kaisen",
    title: "Jujutsu Kaisen",
    tagline: "Curse energy unleashed.",
    synopsis:
      "Swallowing a cursed talisman to save his friends plunges Yuji Itadori into the hidden world of Jujutsu Sorcerers fighting monstrous manifestations of human fear.",
    year: 2020,
    rating: "TV-MA",
    genres: ["Action", "Supernatural"],
    accentColor: "#ef4444",
    backdropGradient:
      "linear-gradient(125deg, #1c1917 0%, #7f1d1d 55%, #3f1d2e 85%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #7f1d1d 0%, #450a0a 65%, #18181b 100%)",
    episodeCount: 47,
    crunchyrollUrl: "https://www.crunchyroll.com/series/GRDV0019R/jujutsu-kaisen",
    episodes: [
      {
        id: "jjk-1",
        number: 1,
        title: "Ryomen Sukuna",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GRDV0019R/jujutsu-kaisen",
      },
    ],
  },
  {
    id: "chainsaw-man",
    title: "Chainsaw Man",
    tagline: "Dreams worth cutting through.",
    synopsis:
      "Left with a crushing debt, Denji merges with his devil dog Pochita and becomes a devil hunter chasing a simple life in a chaotic city.",
    year: 2022,
    rating: "TV-MA",
    genres: ["Action", "Dark Fantasy"],
    accentColor: "#fb923c",
    backdropGradient:
      "linear-gradient(125deg, #1f120b 0%, #9a3412 50%, #431407 82%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #c2410c 0%, #7c2d12 58%, #18181b 100%)",
    episodeCount: 12,
    crunchyrollUrl: "https://www.crunchyroll.com/series/GVDHX8QNW/chainsaw-man",
    episodes: [
      {
        id: "csm-1",
        number: 1,
        title: "Dog & Chainsaw",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GVDHX8QNW/chainsaw-man",
      },
    ],
  },
  {
    id: "dandadan",
    title: "DAN DA DAN",
    tagline: "Ghosts, aliens, and total chaos.",
    synopsis:
      "Two high schoolers bet each other on whether ghosts or aliens are real—and immediately find out both are dangerously true.",
    year: 2024,
    rating: "TV-MA",
    genres: ["Action", "Comedy", "Sci-Fi"],
    accentColor: "#f43f5e",
    backdropGradient:
      "linear-gradient(125deg, #1f1024 0%, #831843 52%, #312e81 84%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #be185d 0%, #4c1d95 62%, #18181b 100%)",
    episodeCount: 12,
    crunchyrollUrl: "https://www.crunchyroll.com/series/GG5H5XQ0D/dan-da-dan",
    episodes: [
      {
        id: "ddd-1",
        number: 1,
        title: "That's How Love Starts, Ya Know!",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GG5H5XQ0D/dan-da-dan",
      },
    ],
  },
  {
    id: "demon-slayer",
    title: "Demon Slayer: Kimetsu no Yaiba",
    tagline: "A blade forged for family.",
    synopsis:
      "After demons slaughter his family, Tanjiro Kamado becomes a Demon Slayer to avenge them and turn his sister Nezuko back into a human.",
    year: 2019,
    rating: "TV-14",
    genres: ["Action", "Historical", "Fantasy"],
    accentColor: "#22c55e",
    backdropGradient:
      "linear-gradient(125deg, #0b1f17 0%, #14532d 48%, #7f1d1d 84%, #141414 100%)",
    cardGradient: "linear-gradient(145deg, #15803d 0%, #14532d 55%, #18181b 100%)",
    episodeCount: 55,
    crunchyrollUrl:
      "https://www.crunchyroll.com/series/GY5P48XEY/demon-slayer-kimetsu-no-yaiba",
    episodes: [
      {
        id: "ds-1",
        number: 1,
        title: "Cruelty",
        durationLabel: "24m",
        url: "https://www.crunchyroll.com/series/GY5P48XEY/demon-slayer-kimetsu-no-yaiba",
      },
    ],
  },
];
