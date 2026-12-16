use leptos::prelude::*;
use leptos_meta::Link;

use crate::components::footer::Footer;
use crate::components::icons::SearchIcon;

#[component]
pub fn Landing() -> impl IntoView {
    view! {
        <Link
            rel="preload"
            href="/assets/fonts/source-serif-4-v15-latin-italic.woff2"
            as_="font"
            type_="font/woff2"
            crossorigin="anonymous"
        />
        <div class="font-sans antialiased overflow-x-hidden bg-surface-800 text-foreground-900">
            // ============================ HERO ============================
            <header class="relative flex flex-col text-center">
                <div class="relative z-0 mx-auto flex w-full max-w-3xl flex-col items-center px-6 pt-14 pb-36 md:pt-20">
                    <div class="inline-flex flex-col items-center select-none" aria-label="Merzah home">
                        <img
                            src="/assets/logo.webp"
                            alt="Merzah emblem"
                            width="224"
                            height="224"
                            fetchpriority="high"
                            class="w-24 h-24 md:w-28 md:h-28 rounded-full object-cover shadow-lg shadow-purple-950/20 ring-1 ring-purple-950/10"
                        />
                        <img
                            src="/assets/logo-text.webp"
                            alt="Merzah"
                            width="600"
                            height="193"
                            fetchpriority="high"
                            class="mt-6 h-14 md:h-16 w-auto"
                        />
                    </div>
                    <h1 class="mt-5 text-xl md:text-2xl font-semibold leading-snug text-foreground-900 antialiased">
                        "Growing in deen and dunya, together."
                    </h1>
                    <p class="mt-5 text-base md:text-lg leading-relaxed text-foreground-600">
                        <span class="md:block">
                            "Merzah gathers your masjid, your neighbors, and your growth into one home for"
                        </span>
                        {" "}
                        <span class="md:block">
                            "everyday faith. Join your community, stay close, and keep moving forward"
                        </span>
                        {" "}
                        <span class="md:block">"in deen and dunya, together every day."</span>
                    </p>
                    <div class="mt-9 flex w-full flex-col items-stretch justify-center gap-4 sm:w-auto sm:flex-row sm:flex-wrap sm:items-center">
                        <a
                            href="/register"
                            class="inline-flex w-full items-center justify-center px-7 py-3.5 rounded-2xl bg-indigo-400 hover:bg-indigo-500 transition-colors duration-300 cursor-pointer text-white text-base font-bold shadow-lg shadow-indigo-500/25 sm:w-auto"
                        >
                            "Get started"
                        </a>
                        <a
                            href="#community"
                            class="inline-flex w-full items-center justify-center px-7 py-3.5 rounded-2xl bg-transparent border-indigo-400 border-2 hover:bg-indigo-200/30 transition-colors duration-300 cursor-pointer text-indigo-400 text-base font-bold sm:w-auto"
                        >
                            "Explore more"
                        </a>
                    </div>
                </div>
            </header>

            // ======================= HIGHLIGHT CARDS =======================
            <section aria-label="What Merzah brings together" class="relative z-10">
                <div class="max-w-6xl mx-auto px-5 sm:px-8 -mt-24">
                    <div class="grid gap-12 text-center sm:grid-cols-2 lg:grid-cols-3 lg:gap-10">
                        <article class="flex h-full flex-col">
                            <h2 class="font-serif text-2xl leading-tight font-bold text-balance text-foreground-900 italic xl:text-[1.7rem]">
                                "Live Mosque Updates"
                            </h2>
                            <p class="mx-auto mt-3 max-w-[36ch] text-[15px] leading-relaxed text-foreground-600">
                                "Live Adhan and Iqamah updates from your masjid."
                            </p>
                            <div class="mt-auto pt-6">
                            <figure
                                aria-hidden="true"
                                class="relative h-60 w-full overflow-hidden rounded-t-full bg-gradient-to-b from-indigo-200 via-amber-100 to-amber-200"
                            >
                                <svg viewBox="0 0 320 220" class="absolute bottom-0 left-0 block h-auto w-full pt-[16%]">
                                    <circle cx="94" cy="78" r="54" fill="#fbbf24" />
                                    <path fill="#a5b4fc" d="M0 128Q80 105 161 151T320 119V220H0Z" />
                                    <path fill="#6366f1" d="M0 159Q130 185 320 111V220H0Z" />
                                    <path
                                        fill="#2a1650"
                                        d="M0 184H48V64L43 56H48L55 25L62 56H67L62 64V184H86V156H98Q92 118 146 94L150 77L154 94Q208 118 202 156H214V184H238V64L233 56H238L245 25L252 56H257L252 64V184H320V220H0Z"
                                    />
                                    <path fill="#fcd34d" d="M103 220v-28q0-10 7-13q7 3 7 13v28" />
                                    <path fill="#fcd34d" d="M123 220v-28q0-10 7-13q7 3 7 13v28" />
                                    <path fill="#fcd34d" d="M143 220v-28q0-10 7-13q7 3 7 13v28" />
                                    <path fill="#fcd34d" d="M163 220v-28q0-10 7-13q7 3 7 13v28" />
                                    <path fill="#fcd34d" d="M183 220v-28q0-10 7-13q7 3 7 13v28" />
                                </svg>
                            </figure>
                            </div>
                            <div class="mt-6 text-[15px] leading-relaxed text-foreground-600">
                                <p>"Imam posts a time"</p>
                                <p aria-hidden="true" class="my-1 font-bold text-[#d4a500]">
                                    "↓"
                                </p>
                                <p class="font-bold text-foreground-900">"You see it instantly"</p>
                            </div>
                        </article>
                        <article class="flex h-full flex-col">
                            <h2 class="font-serif text-2xl leading-tight font-bold text-balance text-foreground-900 italic xl:text-[1.7rem]">
                                "Community Events"
                            </h2>
                            <p class="mx-auto mt-3 max-w-[36ch] text-[15px] leading-relaxed text-foreground-600">
                                "Halaqahs, lectures, workshops, and local gatherings."
                            </p>
                            <div class="mt-auto pt-6">
                            <figure
                                aria-hidden="true"
                                class="relative h-60 w-full overflow-hidden rounded-t-full bg-amber-100"
                            >
                                <svg viewBox="0 0 320 220" class="absolute bottom-0 left-0 block h-auto w-full">
                                    <path fill="#fde68a" d="M0 0H320V220H0Z" />
                                    <path fill="#d4a500" d="M0 88Q160 58 320 84V220H0Z" />
                                    <path fill="#818cf8" d="M0 118Q170 88 320 122V220H0Z" />
                                    <path fill="#2a1650" d="M10 220V145Q10 110 40 100Q70 110 70 145V220" />
                                    <path fill="#2a1650" d="M90 220V145Q90 110 120 100Q150 110 150 145V220" />
                                    <path fill="#2a1650" d="M170 220V145Q170 110 200 100Q230 110 230 145V220" />
                                    <path fill="#2a1650" d="M250 220V145Q250 110 280 100Q310 110 310 145V220" />
                                    <path fill="#c7d2fe" d="M0 202H320V220H0Z" />
                                    <path fill="none" stroke="#2a1650" stroke-width="2" d="M16 26Q160 108 304 26" />
                                    <circle cx="39" cy="46" r="6" fill="#fff7cc" />
                                    <circle cx="69" cy="59" r="6" fill="#fff7cc" />
                                    <circle cx="100" cy="68" r="6" fill="#fff7cc" />
                                    <circle cx="130" cy="73" r="6" fill="#fff7cc" />
                                    <circle cx="160" cy="75" r="6" fill="#fff7cc" />
                                    <circle cx="190" cy="73" r="6" fill="#fff7cc" />
                                    <circle cx="220" cy="68" r="6" fill="#fff7cc" />
                                    <circle cx="251" cy="59" r="6" fill="#fff7cc" />
                                    <circle cx="281" cy="46" r="6" fill="#fff7cc" />
                                </svg>
                            </figure>
                            </div>
                            <div class="mt-6 text-[15px] leading-relaxed text-foreground-600">
                                <p>"A halaqah is posted near you"</p>
                                <p aria-hidden="true" class="my-1 font-bold text-[#d4a500]">
                                    "↓"
                                </p>
                                <p class="font-bold text-foreground-900">"You just show up"</p>
                            </div>
                        </article>
                        <article class="flex h-full flex-col sm:col-span-2 lg:col-span-1">
                            <div class="mx-auto flex w-full max-w-80 flex-1 flex-col sm:max-w-sm lg:max-w-none">
                                <h2 class="font-serif text-2xl leading-tight font-bold text-balance text-foreground-900 italic xl:text-[1.7rem]">
                                    "Deen & Dunya"
                                </h2>
                                <p class="mx-auto mt-3 max-w-[36ch] text-[15px] leading-relaxed text-foreground-600">
                                    "Guided paths in Islamic knowledge, career, and life skills."
                                </p>
                                <div class="mt-auto pt-6">
                            <figure
                                    aria-hidden="true"
                                    class="relative h-60 w-full overflow-hidden rounded-t-full bg-gradient-to-b from-teal-100 to-emerald-200"
                                >
                                    <svg viewBox="0 0 320 220" class="absolute bottom-0 left-0 block h-auto w-full">
                                        <circle cx="218" cy="66" r="38" fill="#fde68a" />
                                        <path fill="#a5b4fc" d="M0 115L101 45L180 113L259 81L320 128V220H0Z" />
                                        <path fill="#6366f1" d="M0 65Q180 172 320 101V220H0Z" />
                                        <path fill="#312e81" d="M0 174Q120 117 320 147V220H0Z" />
                                        <path fill="#d4a500" d="M208 137C151 159 31 164 87 220H204C106 164 183 159 214 137Z" />
                                        <ellipse cx="51" cy="115" rx="10" ry="58" fill="#312e81" />
                                        <ellipse cx="78" cy="126" rx="10" ry="38" fill="#312e81" />
                                        <ellipse cx="268" cy="110" rx="10" ry="44" fill="#312e81" />
                                    </svg>
                                </figure>
                                </div>
                                <div class="mt-6 text-[15px] leading-relaxed text-foreground-600">
                                    <p>"Pick a path"</p>
                                    <p aria-hidden="true" class="my-1 font-bold text-[#d4a500]">
                                        "↓"
                                    </p>
                                    <p class="font-bold text-foreground-900">"The next lesson is ready"</p>
                                </div>
                            </div>
                        </article>
                    </div>
                </div>
            </section>

            // ======================== COURSE SEARCH ========================
            <section
                id="community"
                aria-labelledby="study-heading"
                class="border-b-[9px] border-[#312e81] text-foreground-900"
            >
                <div class="mx-auto grid w-[90%] max-w-[580px] items-end gap-6 pt-[clamp(28px,3.5vw,44px)] min-[821px]:max-w-[1090px] min-[821px]:grid-cols-2 min-[821px]:gap-[6%]">
                    <svg
                        viewBox="0 0 500 330"
                        aria-hidden="true"
                        class="order-last mx-auto block h-auto w-full max-w-[420px] min-[821px]:order-first min-[821px]:max-w-none"
                    >
                        <circle cx="344" cy="102" r="82" fill="#ffdb6c"/>
                        <path fill="#c7d2fe" d="M4 329V175l60-49 61 55v-35l79-65 85 74v30l56-47 47 37v-44l53-38 51 39v197z"/>
                        <path fill="#8585ea" d="M0 330V207h103v-22h62v145m192 0V221l55-37 54 37v109"/>
                        <path fill="#fff2be" d="M20 227h18v25H20zm41 0h18v25H61zm333 4h15v24h-15zm27 0h15v24h-15z"/>
                        <path fill="#4f46e5" d="M0 330q14-49 56-35 16-43 68-20 54-30 88 36 48-60 111-24 86-33 116 12 52-24 61 31z"/>
                        <path fill="#27786d" d="M79 255Q4 206 72 59q13-25 26 0 67 163-19 196M414 282q-57-40 0-137 62 102 0 137"/>
                        <path fill="none" stroke="#19143f" stroke-width="6" d="M83 330V120m0 79-27-32m27 61 27-39m305 141V199m0 45 15-23"/>
                        <path fill="#261d57" d="M218 330V194h52v136M136 246V80l109-72 109 72v166z"/>
                        <path fill="#f6ba24" d="M147 232V82l98-65 98 65v150z"/>
                        <path fill="#312e81" d="M112 85 245 0l133 85-10 13-123-77-123 77z"/>
                        <circle cx="245" cy="55" r="15" fill="#312e81"/>
                        <path fill="#fff7db" d="M241 48a9 9 0 1 0 12 12q-14 2-12-12"/>
                        <path fill="#211a55" d="M161 85h168v59H161zm0 71h168v62H161z"/>
                        <path fill="#fff5cf" d="M169 144v-43h11v43zm47 0V94h17v50zm91 74v-47h13v47zm-135-3v-10h60v10z"/>
                        <path fill="#818cf8" d="M182 144V93h14v51zm57 0V99h11v45zm12 74v-53h16v53zm35 0v-44h20v44zm-109-26v-13h60v13z"/>
                        <path fill="#fbbf24" d="M198 144v-38h14v38zm56 0V96h16v48zm16 74v-42h13v42zm-103-15v-9h61v9z"/>
                        <path fill="#78d9bd" d="M273 100l15-5 18 43-15 6zm-26 69-12-3-13 49 13 3z"/>
                        <path stroke="#fff" opacity=".32" stroke-width="8" d="M220 86l-53 56m138-55-51 56m46 14-53 59"/>
                        <path fill="#120e38" d="M0 330q65-58 128-20 40-60 98 12 75-47 121-7 82-52 153 15z"/>
                        <path fill="#ffcf52" d="M137 318q-36-1-32-34 27 5 32 34m3-4q-10-35 18-45 8 24-18 45m241 5q-29-9-20-35 24 9 20 35"/>
                    </svg>
                    <div class="min-w-0 min-[821px]:pb-[clamp(30px,4vw,60px)]">
                        <h2
                            id="study-heading"
                            class="font-serif text-[clamp(34px,4.3vw,58px)] leading-[1.06] font-bold tracking-[-0.035em] text-balance italic"
                        >
                            "After Maghrib, what will you study?"
                        </h2>
                        <p class="mt-4 mb-6 text-[clamp(16px,1.4vw,18px)] text-pretty">
                            "Look up a topic from your last halaqah or find a course for work."
                        </p>
                        <form role="search" aria-label="Courses" action="/learn" method="get" class="flex gap-2">
                            <label class="flex min-h-[44px] min-w-0 flex-1 items-center gap-3 rounded-xl border border-stroke-muted bg-surface-750 px-4 text-foreground-600 focus-within:border-primary focus-within:ring-2 focus-within:ring-primary/15">
                                <SearchIcon class="h-5 w-5 shrink-0"/>
                                <input
                                    type="search"
                                    name="q"
                                    aria-label="Course topic"
                                    placeholder="Enter a topic"
                                    class="w-full min-w-0 border-0 bg-transparent text-base text-foreground-900 outline-none placeholder:text-foreground-600"
                                />
                            </label>
                            <button
                                type="submit"
                                class="inline-flex min-h-[44px] cursor-pointer items-center justify-center rounded-2xl bg-indigo-400 px-7 py-3.5 text-base font-bold text-white shadow-lg shadow-indigo-500/25 transition-colors duration-300 hover:bg-indigo-500"
                            >
                                "Search"
                            </button>
                        </form>
                        <nav
                            aria-label="Course topics"
                            class="mt-2 flex flex-wrap gap-x-6 max-[521px]:gap-x-5 [&_a]:inline-flex [&_a]:min-h-11 [&_a]:items-center [&_a]:text-[13px] [&_a]:font-semibold [&_a]:tracking-[0.18em] [&_a]:uppercase [&_a]:text-foreground-900 [&_a]:underline [&_a]:decoration-[#f0bd25] [&_a]:decoration-2 [&_a]:underline-offset-8 [&_a:hover]:text-[#4338ca] dark:[&_a:hover]:text-white"
                        >
                            <a href="/learn?q=Quran">"Quran"</a>
                            <a href="/learn?q=Career">"Career"</a>
                            <a href="/learn?q=Family">"Family"</a>
                            <a href="/learn">"All courses"</a>
                        </nav>
                    </div>
                </div>
            </section>

            // ============================ FOOTER ============================
            <Footer/>
        </div>
    }
}
