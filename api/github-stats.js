// Edge-cached Vercel serverless endpoint returning live GitHub stats for dcryptoniun/parget
export default async function handler(_req, res) {
  try {
    const headers = {
      Accept: "application/vnd.github+json",
      "User-Agent": "parget-website",
    };
    if (process.env.GH_SYNC_TOKEN) {
      headers.Authorization = `Bearer ${process.env.GH_SYNC_TOKEN}`;
    }
    const [repoRes, relRes] = await Promise.all([
      fetch("https://api.github.com/repos/dcryptoniun/parget", { headers }),
      fetch("https://api.github.com/repos/dcryptoniun/parget/releases?per_page=10", { headers }),
    ]);

    const repo = repoRes.ok ? await repoRes.json() : {};
    const releases = relRes.ok ? await relRes.json() : [];
    const downloads = Array.isArray(releases)
      ? releases.reduce(
          (sum, r) =>
            sum +
            (Array.isArray(r.assets)
              ? r.assets.reduce((a, x) => a + (x.download_count || 0), 0)
              : 0),
          0
        )
      : 0;
    const latest = Array.isArray(releases) && releases[0] ? releases[0].tag_name : "v0.1.0";

    res.setHeader("Cache-Control", "public, s-maxage=900, stale-while-revalidate=3600");
    res.status(200).json({
      stars: repo.stargazers_count ?? 0,
      forks: repo.forks_count ?? 0,
      downloads,
      latest_tag: latest,
    });
  } catch (err) {
    res.status(200).json({ stars: 0, forks: 0, downloads: 0, latest_tag: "v0.1.0" });
  }
}
