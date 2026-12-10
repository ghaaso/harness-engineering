# ACC-O1: chemical engineering, the unread part of X-029 (catalyst deactivation review)

Reader O1, step 2 of the kit's final-design round, 10 December 2026. In the field's own terms only; nothing is
carried over to the kit. Places are line numbers of the plain copy used by the field account and by
`STEP2-PARTLY-READ.jsonl`: `C:\Users\User\Documents\projects\research-runs\kit-redo-2026-12-07\chemistry\catalyst-deactivation-review\text.squeezed.txt`
(4231 lines). The existing account is entry K8 of `research-tree/build/units/kit-redo/FIELD-CHEMISTRY.md`, which
read lines 26 to 95 and 2377 to 2486; the entries below add what K8 lacks. Following rule 6 of the brief, no
procedure for making, treating or regenerating a catalyst is written: where the text gives treatment recipes
(gases, temperatures and steps of a regeneration or preparation), they are named as present and passed over.
Greek letters and some symbols did not survive the text extraction (for example the symbol of susceptibility, the
alpha and beta of carbon types, theta for coverage); where a law lost a symbol this is said.

| id | key | lines in plain copy | lines read | entries written |
|---|---|---|---|---|
| X-029 | catalyst-deactivation-review | 4231 | 1-25 and 96-3247 (the unread part, whole, except the reference list 3248-4231, class R) | 61 (O1-1 to O1-61) |

## Sections 2.1 to 2.4: the mechanisms in detail (lines 96 to 1394)

## O1-1. Poisoning: an operational, relative definition, and its two time courses (X-029 catalyst-deactivation-review)
- What it is: a species (reactant, product or impurity) chemisorbs strongly on sites "otherwise available for
  catalysis". Whether a species is a poison "depends upon its adsorption strength relative to the other species
  competing for catalytic sites": the same species is a reactant in one reaction and a poison in another
  (lines 96 to 100). Poisoning "may be reversible or irreversible" (line 102). "Regardless of whether the poisoning
  is reversible or irreversible, the deactivation effects while the poison is adsorbed on the surface are the same"
  (lines 110 to 111). Poisons arrive with the feed, concentrate in heavier fractions or ash, or are added on
  purpose (lines 112 to 125).
- Law: none stated (a definition).
- Sizes: reversible case: effects "temporary and ... generally eliminated within a few hours to days after the
  nitrogen source is removed from the feed" (lines 103 to 105); a second reversible case: "weeks to months before
  the lost activity is regained" (lines 106 to 108). "most poisons are irreversibly chemisorbed" (line 108).
- Conditions: reversibility is a property of the poison and site pair; recovery begins only once the source is
  removed from the feed (lines 104 to 105).
- Cannot do: none stated.
- Depends on: O1-4 (how loss is measured).
- Place: section 2.1, lines 96 to 125.

## O1-2. Five ways one adsorbed poison atom lowers activity (X-029 catalyst-deactivation-review)
- What it is: in the conceptual model of sulfur on a metal surface (Figure 1), one strongly adsorbed atom
  (1) physically blocks at least one three- or fourfold site and three or four topside sites; (2) electronically
  modifies its nearest and possibly next-nearest neighbours; (3) may restructure the surface; (4) blocks access of
  adsorbed reactants to each other; (5) prevents or slows surface diffusion of adsorbed reactants (lines 126 to 137).
- Law: none stated.
- Sizes: the electronic effects "do not extend beyond about 5 atomic units" (line 133).
- Conditions: restructuring matters "especially for reactions sensitive to surface structure" (line 135).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.1, lines 126 to 139.

## O1-3. Toxicity depends on the poison's bonding state and on whether the stream can remove it (X-029 catalyst-deactivation-review)
- What it is: poisons are classed by chemical makeup, selectivity for sites and the reactions poisoned (Tables 2 and
  3, lines 140 to 191). For elements of groups VA to VIIA the interaction depends on oxidation state: the more a
  poison atom is shielded by ligands, the less toxic (order H2S, SO2, SO4 2- decreasing, lines 142 to 146).
  "Toxicity also increases with increasing atomic or molecular size and electronegativity, but decreases if the
  poison can be gasified by O2, H2O, or H2 present in the reactant stream" (lines 146 to 149).
- Law: none stated (orderings only).
- Sizes: none stated beyond the orderings.
- Conditions: as stated per poison and metal in Tables 2 and 3 (column layout garbled in extraction, lines 151 to
  191).
- Cannot do: none stated.
- Depends on: O1-1.
- Place: section 2.1, lines 140 to 191.

## O1-4. How poisoning is watched: activity against poison concentration, and five named parameters (X-029 catalyst-deactivation-review)
- What it is: poisoning is characterised by plotting activity, "the reaction rate normalized to initial rate",
  against normalized poison concentration (Figure 2, lines 192 to 194). Three shapes: "selective" (poison takes the
  most active sites first at low concentration), "antiselective" (sites of lesser activity blocked first),
  "nonselective" (activity loss proportional to adsorbed poison) (lines 193 to 197). Five parameters (Table 4,
  lines 208 to 218): activity, susceptibility, toxicity, resistance, tolerance.
- Law: activity a = "Reaction rate at time t relative to that at t = 0"; susceptibility "[ = (a - 1)/C (t)]", the
  negative slope of the activity versus poison concentration curve (the Greek symbol is lost in extraction, line
  212); toxicity: susceptibility for one poison relative to another; resistance: "Inverse of the deactivation rate.
  Property that determines how rapidly a catalyst deactivates"; tolerance a(Csat): "Activity of the catalyst at
  saturation coverage (some catalysts may have negligible activity at saturation coverage)" (lines 208 to 218;
  the table's rows are interleaved in extraction, the pairing above follows the text at lines 200 to 205).
- Sizes: none stated.
- Conditions: the three patterns "are based on the assumption of uniform poisoning of the catalyst surface and
  surface reaction rate controlling, i.e., negligible pore-diffusional resistance. These assumptions, however, are
  rarely met in typical industrial processes" (lines 225 to 228).
- Cannot do: under pore-diffusion limits the curves "mimic the patterns in Figure 2 but do not represent truly
  selective or antiselective poisoning" (lines 232 to 233): the shape of the curve alone does not identify the
  kind of poisoning.
- Depends on: O1-5.
- Place: section 2.1, lines 192 to 236.

## O1-5. Nonuniform poisoning: the poison and the reaction sit in the outer shell and at the bed entrance (X-029 catalyst-deactivation-review)
- What it is: at high temperature and pressure, pore-diffusional resistance makes the reaction, the poison or both
  concentrate in the outer shell of a particle (lines 228 to 232). "if the main reaction is limited to an outer
  shell in a pellet where poison is concentrated, the drop in activity with concentration will be precipitous"
  (lines 234 to 235). Because sulfur adsorption is "generally rapid and irreversible", "H2S adsorbs selectively at
  the entrance to a packed bed and on the outer surface of catalyst particles, making the experimental study and
  modeling of sulfur poisoning extremely difficult" (lines 393 to 396).
- Law: none stated here ("Pore diffusional effects in poisoning ... are treated later", line 236).
- Sizes: none stated.
- Conditions: holds where pore-diffusional resistance is high (severe conditions, lines 227 to 229).
- Cannot do: none stated.
- Depends on: O1-4.
- Place: section 2.1, lines 225 to 236 and 393 to 396.

## O1-6. Sulfur on nickel: adsorbed poison more stable than the bulk compound, so near-total coverage at trace levels (X-029 catalyst-deactivation-review)
- What it is: equilibrium data for H2S on nickel lie on one plot of log(PH2S/PH2) against 1/T (Figure 4). Adsorbed
  sulfur is more stable than the bulk sulfide; the absolute heat of adsorption rises as coverage falls; the
  equilibrium H2S pressure rises with temperature and coverage (lines 244 to 256). Conclusion: "we can expect that
  H2S (and other sulfur impurities) will adsorb essentially irreversibly to high coverage in most catalytic
  processes involving metal catalysts" (lines 262 to 263).
- Law: "G = RT ln(PH2S/PH2) = H - TS" (the Delta signs are lost in extraction), slope of the line H/R, intercept
  -S/R (lines 248 to 249).
- Sizes: bulk Ni3S2 formation H = -75 kJ/mol; adsorption data between H = -125 and -165 kJ/mol for coverages 0.5 to
  0.9; extrapolation to zero coverage gives -250 kJ/mol, surface Ni-S bonds "a factor of 3 more stable than bulk"
  (lines 249 to 254). At 725 K (450 deg C) and coverage 0.5, PH2S/PH2 about 10^-8 to 10^-9, i.e. "half coverage
  occurs at 1-10 ppb H2S, a concentration range at the lower limit of our present analytical capability"; coverage
  above 0.9 at 10^-7 to 10^-6 (0.1 to 1 ppm), concentrations met "after the gas has been processed to remove sulfur
  compounds" (lines 256 to 261).
- Conditions: "These data are typical of sulfur adsorption on most catalytic metals" (lines 261 to 262). A
  contrary finding: at very high H2S concentrations and high temperatures the heat of adsorption falls below that
  of bulk Ni3S2 formation (lines 344 to 350).
- Cannot do: half coverage sits at the lower limit of analytical capability (line 258): the poison level that
  matters can be below what is measurable.
- Depends on: O1-1.
- Place: section 2.1, lines 238 to 263 and 344 to 350.

## O1-7. Poison structure changes with coverage and with the surface's history (X-029 catalyst-deactivation-review)
- What it is: sulfur forms ordered overlayers whose bonding changes with coverage; at higher coverage it
  reconstructs nickel surfaces to rougher, more open structures (lines 264 to 323). The reconstructed structure
  depends on pretreatment: on oxygen-covered Ni(110) exposed to H2S a reconstructed (4 x 1)S forms; on clean Ni(110)
  direct exposure gives no reconstruction (lines 324 to 341). "This emphasizes the complexities inherent in
  predicting the structure and stability of a given poison adsorbed on a given catalyst during a specified
  reaction as a function of different pretreatments or process disruptions, e.g., exposure to air" (lines 341 to
  343). Nickel is "prototypical": similar behaviour is expected in other poison and metal systems, "although none
  have been studied to the same depth" (lines 364 to 366).
- Law: none stated.
- Sizes: S/Nis < 0.25 bonded to four Ni atoms; 0.25 to 0.50 to two; saturation on Ni(100) at 0.5; on Ni(110) and
  Ni(210) 0.74 and 1.09; saturation sulfur concentration constant at 44 ng/cm2 Ni (Table 5: 47, 43, 44.5, 42 and
  44.5 ng S/cm2, each +-1) (lines 268 to 295). Reported saturation stoichiometries on polycrystalline and supported Ni
  0.25 to 1.3 (lines 296 to 297). Reconstruction "probably a general phenomenon" at 300 to 600 K and coverage above
  0.3 (lines 319 to 322). Exposures 3, 8, 25 and 50 L in the sequence of Figure 6 (lines 331 to 337); annealing 460 K
  for 5 min ordered islands (lines 315 to 316); reorientation above 700 K (line 311).
- Conditions: single-crystal values are measured at high vacuum and "the surface is not in equilibrium with gas
  phase H2S/H2" (lines 304 to 307).
- Cannot do: prediction of the adsorbed structure under a given reaction is stated to be complex (lines 341 to
  343, 361 to 363).
- Depends on: O1-6.
- Place: section 2.1, lines 264 to 366.

## O1-8. One poison atom removes several sites for one reactant and none for another: activity and selectivity both move (X-029 catalyst-deactivation-review)
- What it is: adsorbed sulfur poisons H2 and CO adsorption on nickel; the bridged CO state falls rapidly and
  nonlinearly with sulfur coverage while the linear CO state stays constant (lines 367 to 378). "sulfur poisoning
  can affect reaction selectivity as well as activity" (lines 381 to 382).
- Law: none stated.
- Sizes: "about 8-10 Ni atoms for bridged CO adsorption per adsorbed sulfur atom at low sulfur coverage"; bridged CO
  "completely poisoned at about 0.2-0.4 mL of sulfur relative to a saturation coverage of 0.5 mL"; short-range
  effects over "less than 5 atomic units" (lines 374 to 380).
- Conditions: low sulfur coverage for the 8 to 10 figure (line 375).
- Cannot do: none stated.
- Depends on: O1-2.
- Place: section 2.1, lines 367 to 382.

## O1-9. Tolerance and resistance in practice: orders of magnitude lost at parts per billion; studies must be in situ (X-029 catalyst-deactivation-review)
- What it is: methanation activity of Ni, Co, Fe and Ru relative to fresh, against gas-phase H2S (Figure 9): all
  lose "3-4 orders of magnitude" at 15 to 100 ppb; "their sulfur tolerances are extremely low"; the sharp drop
  "suggests highly selective poisoning" (lines 383 to 390). Resistance (rate of poisoning) varies with catalyst
  composition and reaction conditions; additives that selectively adsorb sulfur improve it (lines 390 to 393).
  Adsorption stoichiometry depends on temperature, H2/CO ratio and water pressure; at high CO pressure sulfur may
  leave as COS (lines 397 to 400).
- Law: none stated.
- Sizes: 3 to 4 orders of magnitude at 15 to 100 ppb H2S (lines 387 to 388); Figure 9 conditions 100 kPa, 400 deg C
  (lines 426 to 427). In low-temperature studies the H2S level "must be kept very low, i.e., below 0.1-5 ppm, to
  avoid formation of bulk metal sulfides--a phenomenon that seriously compromises the validity of the results"
  (lines 401 to 404).
- Conditions: "the importance of studying poisoning phenomena in situ under realistic reaction conditions, at low
  process-relevant poison concentrations, and over a process-representative range of temperature and concentration
  conditions is emphasized" (lines 404 to 406).
- Cannot do: a test run outside process-relevant poison levels produces a different phase and invalid results
  (lines 402 to 404).
- Depends on: O1-4, O1-6.
- Place: section 2.1, lines 383 to 406 and 425 to 428.

## O1-10. Deliberate poisoning: a small dose for selectivity, a larger or longer one deactivates (X-029 catalyst-deactivation-review)
- What it is: in several industrial processes the catalyst is poisoned on purpose "in order to improve its
  selectivity" (lines 407 to 408). "these short term, low concentration exposures are beneficial ... while longer
  term or higher concentration exposures poison the catalyst" (lines 409 to 411). Additives poison unwanted side
  reactions such as coking or hydrogenolysis while leaving the wanted one (lines 415 to 421). Such effects are
  "important considerations in setting the minimum gas clean-up requirements" (lines 416 to 417).
- Law: none stated.
- Sizes: none stated (doses not given).
- Conditions: the benefit holds only for short, low exposures (lines 409 to 411).
- Cannot do: none stated.
- Depends on: O1-1.
- Place: section 2.1, lines 407 to 421.

## O1-11. Fouling: physical deposition; coke-sensitive against coke-insensitive reactions (X-029 catalyst-deactivation-review)
- What it is: fouling is "the physical (mechanical) deposition of species from the fluid phase onto the catalyst
  surface, which results in activity loss due to blockage of sites and/or pores. In its advanced stages, it may
  result in disintegration of catalyst particles and plugging of the reactor voids" (lines 432 to 434). Carbon and
  coke are named by origin; coke can range from heavy hydrocarbons to graphite "depending upon the conditions under
  which the coke was formed and aged" (lines 437 to 442). In coke-sensitive reactions unreactive coke sits on
  active sites and activity declines; in coke-insensitive reactions reactive precursors formed on active sites "are
  readily removed by hydrogen (or other gasifying agents)" (lines 445 to 452). "the structure and location of a
  coke are more important than its quantity in affecting catalytic activity" (lines 453 to 454).
- Law: none stated.
- Sizes: none stated.
- Conditions: the mechanism of formation differs between metals and oxides or sulfides (lines 455 to 459).
- Cannot do: the amount of deposit alone does not predict the loss of activity (lines 453 to 454).
- Depends on: none.
- Place: section 2.2.1, lines 430 to 459.

## O1-12. Four modes of carbon on a supported metal, ending in fracture; deposits age into less reactive forms (X-029 catalyst-deactivation-review)
- What it is: carbon may (1) chemisorb as a monolayer or physisorb in multilayers and block sites, (2) totally
  encapsulate a metal particle, (3) plug micro- and mesopores, and in extreme cases (4) grow strong filaments that
  "stress and fracture the support material, ultimately causing the disintegration of catalyst pellets and plugging
  of reactor voids" (lines 461 to 468). Filaments growing from the back of metal particles push them off the
  support; "Thermal or mechanical shock can then cause the carbon filaments to fall off the support, thus
  permanently deactivating the catalyst" (lines 470 to 474). "The more reactive, amorphous forms of carbon formed at
  low temperatures ... are converted at high temperatures over a period of time to less reactive, graphitic forms"
  (lines 487 to 489).
- Law: none stated.
- Sizes: Table 6 gives forms of carbon with temperatures of formation and of reaction with H2 (columns garbled in
  extraction, lines 500 to 512). Table 7 gives three carbon species in steam reforming with their effects
  (encapsulating film: "Progressive deactivation"; whisker-like: "No deactivation of Ni surface. Breakdown of
  catalyst and increasing P"; pyrolytic: encapsulation and increasing pressure drop) and critical parameters
  (lines 514 to 533).
- Conditions: behaviour "is complex": filaments may grow from the top, or carbon may form bulk carbides, under other
  conditions and metals (lines 474 to 476).
- Cannot do: none stated.
- Depends on: O1-11.
- Place: section 2.2.2, lines 460 to 533.

## O1-13. Not all carbon deactivates, but once filament growth starts, failure comes in hours to days (X-029 catalyst-deactivation-review)
- What it is: "some forms of carbon result in loss of catalytic activity and some do not" (line 534). Filaments do
  not necessarily lower intrinsic activity "unless they are formed in sufficient quantities to cause plugging of the
  pores or loss of metal occurs as the carbon fibers are removed during regeneration" (lines 548 to 551). Filament
  growth stops when carbon encapsulates the free surface, which does not happen if the hydrogen or steam ratio is
  high enough (lines 545 to 548).
- Law: none stated.
- Sizes: encapsulating films below 300 to 375 deg C and above 650 deg C; deactivation at 500 to 900 deg C by
  carbidic carbon dissolved to a depth of more than 50 to 70 nm; filaments at 375 to 650 deg C (lines 535 to 545).
  "once initiated, the rates of filamentous carbon formation are sufficiently high to cause catastrophic pore
  plugging and catalyst failure within a few hours to days" (lines 552 to 554).
- Conditions: "regions of carbon forming potential in steam reforming must be carefully avoided" (lines 551 to 552).
- Cannot do: removing filaments in regeneration can itself remove metal (lines 550 to 551).
- Depends on: O1-12, O1-14.
- Place: section 2.2.2, lines 534 to 558.

## O1-14. Net deposition is formation minus gasification; safe windows lie where gasification wins (X-029 catalyst-deactivation-review)
- What it is: "A fundamental principle for coke-insensitive reactions on metals ... is that deactivation rate
  depends greatly on the difference in rates of formation and gasification of carbon/coke precursors" (lines 560
  to 563). "If the rate of gasification, rg, is equal to or greater than that of formation, rf, carbon/coke is not
  deposited" (lines 563 to 564). Both rates rise exponentially with temperature but with different
  pre-exponential factors and activation energies, so the difference changes sign with temperature; formation is
  avoided in the temperature regions where gasification exceeds deposition (lines 565 to 568).
- Law: "rd = rf - rg" (line 563).
- Sizes: in CO methanation on nickel (Figure 14): below 600 K (1/T > 1.66 x 10^-3 K^-1) gasification exceeds
  formation and nothing is deposited; at 600 to 700 K carbon accumulates and converts to a deactivating polymeric
  film; above 700 K (1/T < 1.43 x 10^-3 K^-1) hydrogenation exceeds formation; "the 'safe' regions ... are below 600 K
  and above 700 K" (lines 568 to 576).
- Conditions: "these regions will vary somewhat with reactant concentrations and catalyst activity" (lines 576 to
  577). The same principle holds in steam reforming, where operation must stay above a temperature below which a
  polymer film forms (lines 577 to 579).
- Cannot do: none stated.
- Depends on: O1-11.
- Place: section 2.2.2, lines 559 to 582.

## O1-15. The rate of carbon build-up depends on the catalyst's own structure (X-029 catalyst-deactivation-review)
- What it is: rate of carbon accumulation varies with metal type, crystallite size, promoter and support (lines 590
  to 592). Noble metals make little carbon because of lower carbon mobility or solubility (lines 594 to 596); oxide
  supports or additives moderate the rate (lines 602 to 618). Carbon formation is structure-sensitive: "catalysts
  containing larger Pt crystallites deactivate more rapidly than those containing small crystallites"; for nickel
  "formation of filamentous carbon occurs at lower rates in catalysts containing smaller metal crystallites"
  (lines 619 to 625). Common activation energies suggest one rate-determining step, "probably the diffusion of
  carbon through the metal crystallites" (lines 585 to 589).
- Law: none stated (orderings: Fe > Co > Ni for filament activity, line 593; support orders lines 605 to 608).
- Sizes: activation energies 125 to 139 kJ for nickel "independent of hydrocarbon structure" (lines 585 to 586);
  filament formation on Co, Fe, Ni above 350 to 400 deg C (lines 592 to 593); 0.5% of one additive "substantially
  increases" filament rate (lines 599 to 600); in one study 90% of carbon on the support while deactivation was due
  to carbon on the metal (lines 614 to 616).
- Conditions: as stated per system.
- Cannot do: the 90% figure shows that where most deposit sits is not where the damage is (lines 614 to 616).
- Depends on: O1-14.
- Place: section 2.2.2, lines 583 to 625.

## O1-16. Which carbon blockage is reversible (X-029 catalyst-deactivation-review)
- What it is: carbon deactivates chemically (chemisorption, carbide) or physically and mechanically (site blocking,
  encapsulation, pore plugging, pellet destruction) (lines 626 to 629). "Blocking of catalytic sites by chemisorbed
  hydrocarbons, surface carbides, or relatively reactive films is generally reversible" in gasifying atmospheres
  (lines 629 to 630). The same carbon species and causes are found on cobalt as on nickel (lines 632 to 636).
- Law: none stated.
- Sizes: none stated.
- Conditions: reversibility is stated for the reactive forms only.
- Cannot do: none stated.
- Depends on: O1-12.
- Place: section 2.2.2, lines 626 to 636.

## O1-17. Coke on acidic oxides and sulfides: precursors ranked, and deposits harden over the cycle (X-029 catalyst-deactivation-review)
- What it is: coke on oxides and sulfides comes mainly from acid-site-catalysed cracking; polynuclear carbocations
  "can continue to grow on the surface for a relatively long time before a termination reaction" (lines 638 to
  647). Reactivity for coke formation decreases "polynuclear aromatics > aromatics > olefins > branched alkanes >
  normal alkanes" (lines 650 to 652). Coke ranges in composition and reactivity "depending upon the time on stream
  and temperature" (lines 655 to 658). In one hydroprocessing case three types: Type I, reversibly adsorbed, "during
  the first part of the cycle at low temperature"; Type II, reversibly adsorbed, "early in the coking process";
  Type III, a crystalline "mesophase ... formed after long reaction times at high temperature. This hardened coke
  causes severe deactivation" (lines 659 to 665).
- Law: none stated.
- Sizes: weight percent coke on silica-alumina at 500 deg C: 0.06, 3.8, 12.5 and 23% for four feeds of rising ring
  count (lines 652 to 654).
- Conditions: the classification is for one process (residuum hydrodesulfurization, line 658).
- Cannot do: none stated.
- Depends on: O1-11.
- Place: section 2.2.3, lines 637 to 670.

## O1-18. Acid strength and pore size set coke yield; little coke in molecular pores costs much activity (X-029 catalyst-deactivation-review)
- What it is: rate and extent of coking rise with acid strength and concentration; coke yield falls with
  decreasing pore size at fixed acidity (shape selectivity) (lines 672 to 676). "However, in pores of molecular
  diameter, a relatively small quantity of coke can cause substantial loss of activity" (lines 678 to 679). Coke
  yield varies into the particle and along the bed with film mass transport and pore diffusion (lines 679 to 682).
- Law: none stated.
- Sizes: coke yield 0.4% for a zeolite with pores 0.54 x 0.56 nm against 2.2% for one with 0.72 nm apertures (lines
  676 to 678).
- Conditions: fixed acid strength and concentration for the pore-size effect (line 675).
- Cannot do: none stated.
- Depends on: O1-5 (nonuniformity), O1-17.
- Place: section 2.2.3, lines 672 to 682.

## O1-19. Two regimes of coke deactivation: site poisoning at low coking, pore blockage at high (X-029 catalyst-deactivation-review)
- What it is: on oxides the chemical loss is strong adsorption of coke on acid sites, the physical loss pore
  blockage (lines 683 to 690). In one case early coke selectively poisons strong acid sites without affecting
  porosity, because the pores are large (lines 690 to 694). On bifunctional catalysts soft coke forms on the metal
  and hard coke on the support; the hard coke "is mainly responsible for deactivation" (lines 695 to 703). In
  zeolites: deactivation and coking are shape-selective; deactivation is "mainly due to the formation and retention
  of heavy aromatic clusters in pores and pore intersections"; "acid-site poisoning ... dominates at low coking rates,
  low coke coverages ..., and high temperatures, while [pore blockage] dominates at high reaction rates, high coke
  coverages, and low temperatures" (lines 707 to 714). "pore size and pore structure are probably more important
  than acid strength and density under typical commercial process conditions" (lines 714 to 715). Four modes with
  rising severity: reversible adsorption on acid sites; irreversible adsorption with partial blocking of
  intersections; partial steric blocking of pores; extensive blocking by exterior deposits (lines 716 to 724). At
  short contact times deactivation is mainly acid-site poisoning; at long contact times coke deposits at outer pore
  openings and "deactivation is dominated by pore-mouth blockage" (lines 734 to 740).
- Law: none stated.
- Sizes: the low-coverage regime boundary "in Y-zeolite below 2 wt%" (lines 711 to 712); coke clusters of three to
  seven rings, C30H40 to C40H44, 0.9 x 1.1 nm to 1.1 x 1.5 nm, sized to be trapped in supercages (lines 730 to 733);
  study at 450 deg C (line 726).
- Conditions: "deactivation is typically more rapid in zeolites having small pores or apertures and/or a
  monodimensional structure" (lines 715 to 716); amount, structure and location of coke depend strongly on the
  precursor (lines 740 to 745).
- Cannot do: none stated.
- Depends on: O1-17, O1-18.
- Place: section 2.2.3, lines 683 to 745.

## O1-20. Sintering: loss of surface by crystallite growth; many coupled paths; easier prevented than cured (X-029 catalyst-deactivation-review)
- What it is: thermal deactivation is (1) loss of catalytic surface by crystallite growth, (2) loss of support area
  by collapse and of catalytic area by pore collapse, (3) transformation to noncatalytic phases (lines 748 to 751).
  Three growth mechanisms: crystallite migration and coalescence, atomic migration and capture by larger crystallites,
  and (very high temperature) vapour transport (lines 756 to 762). Redispersion is "the reverse of crystallite
  growth" under particular atmospheres (lines 762 to 765; its conditions are a treatment and are passed over). Which
  mechanism operates is in dispute; atomic migration is expected at lower temperatures, crystallite migration early
  and at higher temperatures (lines 768 to 773); twelve coupled elementary processes are listed and "a few or all of
  these processes may be important" (lines 774 to 787). "In general, thermal sintering processes are kinetically
  slow (at moderate reaction temperatures) and irreversible or difficult to reverse. Thus, sintering is more easily
  prevented than cured" (lines 788 to 789).
- Law: none stated here (see O1-23).
- Sizes: "generally take place at high reaction temperatures (e.g., > 500 deg C) and are generally accelerated by
  the presence of water vapor" (lines 752 to 753).
- Conditions: as above.
- Cannot do: focusing on one mechanism "is a simplification that ignores the possibility that all mechanisms may
  occur simultaneously" (lines 774 to 777).
- Depends on: none.
- Place: section 2.3.1, lines 746 to 789.

## O1-21. What sets the sintering rate, with one measured time course (X-029 catalyst-deactivation-review)
- What it is: temperature, atmosphere, metal type, dispersion, promoters or impurities, and support area, texture and
  porosity are the principal parameters (lines 791 to 793). "Sintering rates increase exponentially with
  temperature" (line 793); metals sinter faster in oxygen than in hydrogen; water vapour increases the rate (lines
  793 to 797). Table 8 (lines 798 to 818) gives the effects; pores impede migration, "especially micropores and
  mesopores with pore diameters about the same size as the metal crystallites" (lines 899 to 901). Stability in a
  reducing atmosphere generally falls with the metal's melting temperature (lines 824 to 826).
- Law: none stated beyond exponential dependence on T.
- Sizes: Eact "varies from 30 to 150 kJ/mol" and "decreases with increasing metal loading" (lines 801 to 802);
  metal-support interactions "weak (bond strengths of 5-15 kJ/mol)" (line 810). Normalized dispersion against time
  (Figure 18): at 650 deg C and above surface loss is significant, "70% loss of the original metal surface area within
  50 h at 750 deg C" (lines 820 to 823). Orders of atmosphere and support in Table 8 (lines 801 to 817).
- Conditions: measured by hydrogen chemisorption in hydrogen atmosphere (lines 821 to 822).
- Cannot do: none stated.
- Depends on: O1-20.
- Place: section 2.3.2, lines 790 to 833 and 896 to 901.

## O1-22. Thresholds of mobility: the Huttig and Tamman temperatures (X-029 catalyst-deactivation-review)
- What it is: the driving forces for dissociation and diffusion of surface atoms are both "proportional to the
  fractional approach to the absolute melting point temperature (Tmp)" (lines 834 to 836). At the Huttig temperature
  less strongly bound surface atoms at defects become mobile; at the Tamman temperature bulk atoms become mobile;
  "sintering rates of a metal or metal oxide are significant above the Huttig temperature and very high near the
  Tamman temperature" (lines 837 to 841). An impurity that turns the surface into a low-melting compound lowers the
  threshold: traces of chlorine produce a mobile chloride phase (lines 844 to 847).
- Law: Huttig temperature "0.3Tmp", Tamman temperature "0.5Tmp" (lines 837 to 839, again at 1357 to 1358).
- Sizes: the chloride phase has a Tamman temperature of "79-174 deg C (352-447 K) relative to 405-527 deg C (678-800 K)"
  for the metal or its oxides, reacting at "about 225 deg C (500 K)" (lines 845 to 847). Table 9 lists melting, Tamman
  and Huttig temperatures for metals and compounds (columns scrambled in extraction, lines 849 to 895).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O1-20.
- Place: section 2.3.2, lines 834 to 895.

## O1-23. The sintering rate law: decay toward a nonzero limit, not toward zero (X-029 catalyst-deactivation-review)
- What it is: the historical simple power law (SPLE) "is, in general, not valid for sintering processes because it
  assumes that surface area or dispersion ultimately reaches zero, given sufficient time, when in fact ... a nonzero or
  limiting dispersion is observed after long sintering times"; its order also varies with time and temperature, so
  "data obtained for different samples and different reaction conditions cannot be quantitatively compared" (lines
  902 to 915). The general power law (GPLE) adds a term for the asymptote and allows the effects of temperature,
  atmosphere, metal, promoter and support to be determined quantitatively (lines 915 to 926).
- Law: SPLE, equation (1): -d(D/D0)/dt = ks (D/D0)^n (layout garbled in extraction, lines 903 to 906); GPLE as given
  in the footnote of Table 10: "-d(D/D0)/dt = ks[D/D0 - Deq/D0]m, where m = 2" (line 939); equation (2) adds
  "-Deq/D0 to account for the observed asymptotic approach ... to a limiting dispersion Deq at infinite time; m, the
  order of sintering, is found to be either 1 or 2" (lines 918 to 921).
- Sizes: SPLE order n "may vary from 3 to 15" (line 908). Table 10, second-order ks in h^-1 at 400, 650, 700 and
  750 deg C and Eact: 0.6% Pt/Al2O3 in H2, D0 about 0.85: 0.007, 0.310, 0.530, 1.32, 79 kJ/mol; 5% Pt/Al2O3 in H2, D0
  0.10: 0.420, 0.76, 0.84, 0.97, 13; 15% Ni/Al2O3 in H2, D0 0.16: 0.004, 0.083, 0.13, 0.27, 66; 0.6% Pt/Al2O3 in air:
  0.024, 0.29, 0.41, 0.75, 52; 5% Pt/Al2O3 in air: 0.014, 1.46, 2.79, 8.51, 97; 1.8% Ag/Al2O3 in air, D0 0.36: 0.69 at
  400 deg C (lines 929 to 936). Ni sinters slower than Pt on alumina, "an unexpected result", possibly a stronger
  metal-support interaction (lines 924 to 926).
- Conditions: GPLE with m = 2 in the compiled treatment (lines 921 to 923).
- Cannot do: SPLE cannot compare data across samples or conditions (lines 914 to 915).
- Depends on: O1-21.
- Place: section 2.3.2, lines 902 to 939.

## O1-24. Model systems give mechanism, commercial catalysts give rates; mechanisms change over time (X-029 catalyst-deactivation-review)
- What it is: studies of commercial catalysts give "useful rate data that can be used to predict sintering rates";
  studies of model systems give insight into mechanisms, "although the results cannot be quantitatively extrapolated
  to predict behavior of commercial catalysts" (lines 940 to 944). Evidence: crystallite migration "mainly in
  well-dispersed systems early in the sintering process", atomic migration "mainly at longer sintering times",
  spreading mainly in oxygen (lines 945 to 948). Under reaction "the surface is dynamic": adsorbates restructure it
  rapidly and faceting follows slowly (lines 948 to 951).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: model results do not extrapolate quantitatively (lines 943 to 944).
- Depends on: O1-20, O1-23.
- Place: section 2.3.2, lines 940 to 955.

## O1-25. Carrier sintering by phase transformation: stepwise loss of area (X-029 catalyst-deactivation-review)
- What it is: oxide carriers sinter by surface diffusion, solid-state diffusion, evaporation and condensation, grain
  boundary diffusion and phase transformation (lines 958 to 960). Additives and impurities change thermal stability;
  steam accelerates support sintering; dispersed metal can accelerate support area loss (lines 962 to 971). Alumina
  passes through a sequence of phases as temperature rises, and the area drops at each; the last step "is associated
  with collapse of the microporous structure and formation of the dense hcp phase" (lines 972 to 984).
- Law: none stated.
- Sizes: transitions between 300 and 450 deg C, at about 850, about 1000 and about 1125 deg C; surface areas of the
  five phases "approximately 400, 200, 120, 50, and 1 m2/g" (lines 976 to 982). Transition temperatures depend on
  crystal size and moisture (lines 975 to 976).
- Conditions: as stated.
- Cannot do: none stated.
- Depends on: O1-20.
- Place: section 2.3.3, lines 956 to 991.

## O1-26. How much activity a lost area costs: structure-sensitive against structure-insensitive reactions (X-029 catalyst-deactivation-review)
- What it is: specific activity (per catalytic area) may rise or fall with crystallite size if the reaction is
  structure-sensitive, or stay the same if it is structure-insensitive; "for a structure-sensitive reaction, the
  impact of sintering may be either magnified or moderated; while for a structure insensitive-reaction ... the
  decrease in mass-based activity is proportional to the decrease in metal surface area" (lines 994 to 1000).
- Law: for structure-insensitive reactions, mass-based activity proportional to metal surface area (lines 999 to
  1000).
- Sizes: none stated.
- Conditions: CO hydrogenation on Co, Ni, Fe, Ru "largely structure-insensitive in catalysts of moderate loading and
  dispersion" (lines 1001 to 1002).
- Cannot do: none stated.
- Depends on: O1-21.
- Place: section 2.3.4, lines 993 to 1002.

## O1-27. Reaction with the gas phase to a new, inactive phase (X-029 catalyst-deactivation-review)
- What it is: besides poisoning, three chemical routes: gas reacts with the catalyst to give inactive phases,
  volatile compounds, or chemical-assisted sintering; solid-support or solid-promoter reactions; and solid-state
  transformations (lines 1004 to 1010). For a given reaction one phase (metal, oxide, sulfide or carbide) is usually
  far more active; "If, therefore, one of these metal catalysts is oxidized, sulfided, or carbided, it will lose
  essentially all of its activity"; the difference from poisoning is "the formation of a new phase altogether" (lines
  1013 to 1020). Examples (Table 11) include phase changes during reaction and during regeneration in steam, and
  support breakdown with pore plugging (lines 1021 to 1037).
- Law: none stated.
- Sizes: Table 11 gives oxidant thresholds of ">50 ppm" and ">0.16 ppm" for two iron oxidation cases and a 400 ppm
  and 100 to 400 ppm gas composition (table garbled, lines 1047 to 1052); one transformation "above about 500 deg C"
  (lines 1032 to 1033).
- Conditions: several cases occur "at high conversions and hence high PH2O" or during regeneration (lines 1024, 1031
  to 1033).
- Cannot do: none stated.
- Depends on: none.
- Place: section 2.4.1.1, lines 1003 to 1080.

## O1-28. Loss of the active material as vapour: three kinetic regimes, and replacement at a fixed interval (X-029 catalyst-deactivation-review)
- What it is: direct vaporisation is insignificant; loss through volatile compounds (carbonyls, oxides, sulfides,
  halides) "can be significant over a wide range of conditions, including relatively mild conditions" (lines 1083
  to 1086). "there is surprisingly little information available on their rates of formation during catalytic
  reactions" (lines 1102 to 1104). Volatile species may decompose downstream as large crystallites (lines 1164 to
  1170, 1215 to 1219); in one modelled case an initially sharp size distribution became bimodal within several hours,
  modelled as Ostwald ripening with transport of mobile intermediates, and "Long-term simulations were found to
  predict reasonably well the ultimate state of the catalyst" (lines 1171 to 1177). Sharp edges and corners are lost
  first (lines 1181 to 1185). In a gauze catalyst, loss of the volatile metal leaves the surface enriched in an
  inactive component, "requiring shutdown and catalyst replacement every 3-12 months"; the lost metal is captured by a
  second gauze placed below (lines 1206 to 1214). Restructuring without much metal loss can still weaken a gauze
  mechanically (lines 1232 to 1233).
- Law: three regimes stated in words (lines 1249 to 1259): "(1) At low temperatures and partial pressures of the
  volatilization agent (VA), the overall rate of the process is limited by the rate of volatile compound formation.
  (2) At intermediate temperatures and partial pressures of the VA, the rate of formation of the volatile compound
  exceeds the rate of decomposition. Thus, the rate of vaporization is high, the vapor is stable, and metal loss is
  high. (3) At high temperatures and partial pressures of the VA, the rate of formation equals the rate of
  decomposition, i.e., equilibrium is achieved"; there the compound "may be too unstable to form or may decompose
  before there is an opportunity to be transported".
- Sizes: 50% Ru loss after 100 h in a real exhaust, with about 20% loss of NO reduction activity (lines 1111 to 1114);
  rapid deactivation at PCO above 20 kPa and below 425 deg C (lines 1164 to 1167); up to 40% Ru loss in 24 h at 175 to
  275 deg C; less loss for 3 nm crystallites than for 1.3 nm (lines 1196 to 1202); Pt loss 0.05 to 0.3 g per ton of
  product at about 900 deg C, enough "to provide a substantial economic incentive for Pt recovery" (lines 1206 to
  1211); replacement every 3 to 12 months (line 1214); surface particles 1 to 10 micrometres after 45 h etching
  (lines 1226 to 1236). Volatile-compound formation temperatures in Table 12 (lines 1092 to 1101).
- Conditions: crystallite size and support also set the rate of loss (lines 1257 to 1259); carbon deposition partly
  inhibited loss at higher temperature (lines 1202 to 1203).
- Cannot do: "relatively few definitive studies" exist; the general mechanism is "postulated" (lines 1245 to 1248).
- Depends on: O1-27.
- Place: section 2.4.1.2, lines 1082 to 1262.

## O1-29. The probe that destroys what it measures: surface area measurement by one gas removes metal (X-029 catalyst-deactivation-review)
- What it is: loss of nickel during CO chemisorption above 0 deg C "is also a serious problem; moreover, this loss is
  catalyzed by sulfur poisoning"; because of the metal loss and "ill-defined adsorption stoichiometries, researchers
  are advised to avoid using CO chemisorption for measuring nickel surface areas; instead, hydrogen chemisorption, an
  accepted ASTM method with a well-defined adsorption stoichiometry, is recommended" (lines 1186 to 1191).
- Law: none stated.
- Sizes: above 0 deg C (line 1186).
- Conditions: none stated beyond the above.
- Cannot do: none stated.
- Depends on: O1-28.
- Place: section 2.4.1.2, lines 1186 to 1192.

## O1-30. Solid-state transformation: the active phase is a high-energy precursor of a stable inactive one (X-029 catalyst-deactivation-review)
- What it is: solid-state diffusion and reaction degrade complex multicomponent catalysts; "it is difficult in most
  of these reactions to know the extent to which the solid-state processes ... are affected by surface reactions"
  (lines 1264 to 1270). Delmon's principles: "(1) the active catalytic phase is generally a high-surface-area defect
  structure of high surface energy and as such a precursor to more stable, but less active phases and (2) the basic
  reaction processes may itself trigger the solid-state conversion of the active phase to an inactive phase" (lines
  1315 to 1319). In a redox (Mars van Krevelen) oxidation the slightly reduced open structures are the most active and
  selective; "more complete reduction ... leads to formation of [a phase] having substantially lower selectivity"; an
  oxygen donor that supplies oxygen by spillover "prevents overreduction and deactivation" (lines 1338 to 1351).
  Table 14 lists cases including migration of a promoter to the pellet centre driven by a thermal gradient (lines
  1282 to 1314).
- Law: none stated (two principles in words).
- Sizes: one transformation at T > 800 deg C, one at T < 420 to 430 deg C (Table 14, lines 1287, 1300 to 1301).
- Conditions: overlap with O1-27 acknowledged (lines 1272 to 1274).
- Cannot do: the separation of solid-state from surface effects is an "inherent limitation" (line 1270).
- Depends on: O1-27.
- Place: section 2.4.2, lines 1263 to 1351.

## O1-31. Chemical-assisted sintering: restructuring by adsorbates below the thermal thresholds (X-029 catalyst-deactivation-review)
- What it is: reactants and products roughen metal surfaces, a restructuring like thermal sintering "but at
  temperatures which are below the Tamman or Huttig temperatures" and so attributed to the gas-solid interaction
  (lines 1354 to 1360). Three cases: carbonyl transport and downstream decomposition to large crystallites, with
  aluminate formation at the reactor exit where steam pressure is highest (lines 1362 to 1365); a single-crystal
  surface roughened by CO under pressure (lines 1366 to 1375); supported atoms clustering at room temperature under
  trace CO, with hydroxyl-bound atoms acting as anchoring points (lines 1376 to 1394).
- Law: none stated.
- Sizes: exit temperature 450 deg C (line 1365); 4 bar or 4 MPa (both given, lines 1366 and 1374), H2/CO = 2, 523 K,
  1 h, peaks about four atoms high (lines 1366 to 1372); room temperature, CO at 5 x 10^-10 mbar, 0.2 ML deposited, a
  36-frame record over 1 h 50 min, cluster formed within about 30 minutes plus a further 25 minutes (lines 1376 to
  1394).
- Conditions: below 0.3 and 0.5 of the melting point (lines 1357 to 1358).
- Cannot do: none stated.
- Depends on: O1-22, O1-28.
- Place: section 2.4.3, lines 1353 to 1394.

## Sections 2.5 and 2.6: mechanical failure and the summary of mechanisms (lines 1395 to 1682)

Reader C1 classed lines 1395 to 1672 as `?`. Read whole: the section treats wear of the catalyst body by load,
collision and stress, with its time scales and the tests that watch it; it is inside the purpose (loss of activity
of a working part). Preparation recipes (Table 15 preparation column, lines 1504 to 1556) are passed over.

## O1-32. Three forms of mechanical failure, and how each is observed (X-029 catalyst-deactivation-review)
- What it is: forms depend on reactor type: "(1) crushing ... due to a load in fixed beds; (2) attrition, the size
  reduction, and/or breakup of catalyst granules or pellets to produce fines, especially in fluid or slurry beds;
  and (3) erosion of catalyst particles or monolith coatings at high fluid velocities in any reactor design" (lines
  1397 to 1401). Observation: attrition shows as smaller or rounded particles under a microscope; coating loss by
  scanning a channel cross-section; "Large increases in pressure drop in a catalytic process are often indicative
  of fouling, masking, or the fracturing and accumulation of attritted catalyst in the reactor bed" (lines 1401 to
  1405). Catalysts are vulnerable because they are agglomerates of aggregates of primary particles, and
  "agglomerates have, in general, considerably lower strengths than the primary particles and aggregates" (lines
  1406 to 1411).
- Law: none stated.
- Sizes: pellets 50 micrometres to several millimetres, made of 0.02 to 2 micrometre aggregates of 10 to 100 nm
  primary particles (lines 1407 to 1409).
- Conditions: as stated per reactor type.
- Cannot do: pressure drop is a shared symptom of fouling, masking and fracture (lines 1404 to 1405): it does not
  name the cause.
- Depends on: none.
- Place: section 2.5.1, lines 1395 to 1411.

## O1-33. Two mechanisms of size reduction, three sources of stress (X-029 catalyst-deactivation-review)
- What it is: "(1) fracture of agglomerates into smaller agglomerates of approximately 0.2d0-0.8d0 and (2) erosion
  (or abrasion) from the surface ... of aggregates of primary particles having diameters ranging from 0.1 to 10"
  micrometres (lines 1412 to 1416). Erosion is caused by mechanical stress; fracture by mechanical, thermal or
  chemical stress (lines 1416 to 1417). Mechanical: collisions with particles or walls, shear from turbulent eddies
  or collapsing bubbles (lines 1417 to 1419). Thermal: rapid heating or cooling, magnified by gradients across
  particles and by different expansion coefficients at interfaces, which can separate coatings (lines 1419 to
  1423). Chemical: phases of different density formed by reaction inside a particle; carbon filaments overfilling
  pores generate "enormous stresses" (lines 1423 to 1428). Which mechanism participates depends on stress magnitude,
  strength and toughness, agglomerate size and area, and crack size and radius (lines 1433 to 1435). "Erosion
  (abrasion) occurs when the stress ... exceeds the agglomerate strength"; "Erosion rate is reportedly proportional
  to the external surface area of the catalyst; thus, erosion rate increases with decreasing agglomerate size"
  (lines 1436 to 1439).
- Law: erosion rate proportional to external surface area (lines 1437 to 1439).
- Sizes: fragments 0.2 d0 to 0.8 d0 by fracture; 0.1 to 10 micrometres by erosion (lines 1413 to 1416).
- Conditions: erosion begins when stress exceeds bonding strength between primary particles (lines 1436 to 1437).
- Cannot do: none stated.
- Depends on: O1-12 (filaments), O1-34.
- Place: sections 2.5.1 and 2.5.2.1, lines 1412 to 1439.

## O1-34. Brittle fracture: flaws multiply stress; fracture toughness sets the threshold (X-029 catalyst-deactivation-review)
- What it is: ceramics under tensile stress near the yield point "almost always undergo brittle fracture before
  plastic deformation can occur"; cracks propagate perpendicular to the stress from internal and surface flaws,
  which "are stress multipliers" (lines 1441 to 1450). "Crack propagation and fracture are likely if the right hand
  side of Equation 3 exceeds the experimental value of plane strain fracture toughness" (lines 1457 to 1458). Porosity
  lowers modulus and flexural strength in tension by stress amplification (lines 1466 to 1469). In compression there
  is no amplification by flaws or pores, so ceramics are "much stronger (approximately a factor of 10) than in
  tension"; residual surface compression (tempering) and binders that allow plastic deformation raise strength
  (lines 1477 to 1484).
- Law: stress multiplied by "2(a/r)0.5" (a crack length, r tip radius; the exponent is 0.5) (lines 1447 to 1448);
  equation (3), "KIc Y ( )0.5" with Y dimensionless "often close to 1.0-2.0", the applied stress and a the crack
  length or half the internal crack (symbols lost in extraction; the form KIc = Y sigma (pi a)^0.5 is not printed
  legibly and is not restored here) (lines 1452 to 1457).
- Sizes: a/r from 2 to 1000, so "the effective stress at the tip of a crack can be 4-60 times the applied stress"
  (lines 1448 to 1449). Ceramic fracture toughness "typically below 10 MPa(m)0.5"; alumina 99.9% 4 to 6, fused silica
  0.8, zirconia 7 to 12 MPa(m)0.5; flexural strengths 280 to 550, 100 and 800 to 1500 MPa (lines 1459 to 1462).
  Porosity 0 to 50% cuts modulus and flexural strength by 75 and 85% (lines 1468 to 1469); porous supports might lie
  at 30 to 40 MPa, while measured yield strengths of a common support are "factors of 3-50 lower" (lines 1470 to
  1472).
- Conditions: tension; compression behaves differently (lines 1477 to 1480).
- Cannot do: none stated.
- Depends on: none.
- Place: sections 2.5.2.2 to 2.5.2.4, lines 1440 to 1484.

## O1-35. Agglomerate strength comes from inter-particle bonds; real catalyst bodies are far weaker than sintered ceramics (X-029 catalyst-deactivation-review)
- What it is: agglomerate strength "is dependent upon the strengths of chemical and physical bonds, including the
  cohesive energy, between primary particles" and "would depend greatly on the preparation" (lines 1487 to 1491).
  Bonds in catalyst agglomerates are "typically physical in nature (e.g., involve van der Waals forces)", those in
  sintered ceramics "principally chemical because of solid bridging" (lines 1498 to 1501). "Generally, stronger
  materials have greater attrition resistance" (lines 1558 to 1559).
- Law: none stated.
- Sizes: one alumina agglomerate breaks at 5 to 10 MPa against 280 to 550 MPa for heat-treated alumina; about 85 to
  95% of the difference from porosity, 5 to 15% from bonding (lines 1493 to 1498); catalyst agglomerates "typically
  factors of 3-50 lower" than heat-treated ceramics of similar porosity (lines 1501 to 1503). Table 15 strengths
  from 0.035 to 1500 MPa and attrition indices 0.033 and 0.177 wt%/h (rows garbled, lines 1504 to 1550). Preparation
  differences give 17, 30 and 15 times strength differences; the 17-times-stronger material attrits 5 times slower
  (lines 1552 to 1561).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O1-34.
- Place: section 2.5.3, lines 1485 to 1561.

## O1-36. Which attrition mechanism dominates depends on the material; the mechanism changes over time in service (X-029 catalyst-deactivation-review)
- What it is: the mechanism "can vary with catalyst or support preparation, crush strength, and with reactor
  environment; it can also vary with the mechanical test method" (lines 1562 to 1563). Three conflicting bodies of
  evidence (lines 1564 to 1589): in one fluid process, new catalyst added to replace attrition losses splits into
  weak agglomerates that "break up fairly rapidly by fracture", after which strong agglomerates "are slowly abraded"
  to fines; in another, the stronger material fractures and the weaker erodes; in a third, mechanism and rate are
  "independent of agglomerate strength, but depend instead on the type of material". Conclusion: "which of the two
  attrition mechanisms predominates depends much more on material composition and type than on agglomerate
  strength. However, irrespective of mechanism, the rate of attrition is usually greater for the weaker material"
  (lines 1590 to 1593).
- Law: none stated.
- Sizes: fresh particles 50 to 150 micrometres; abraded fines 1 to 10 micrometres (lines 1566 to 1569); 30
  micrometre agglomerates fracture to 5 to 15 micrometres, 90 micrometre ones erode to 0.1 to 5 (lines 1572 to
  1576); equal strengths 6.3 and 6.2 MPa, yet one material's 5 to 30 micrometre fraction rose from 45 to 85% and its
  1 micrometre-or-less fraction from 2 to 50%, the other showed a 20% increase in fines (lines 1579 to 1584); a pilot
  plant: "following one day of operation, the filter system was plugged with catalyst fines ... forcing shutdown"
  (lines 1586 to 1589); fines rose from 0 to 65% in 25 min of ultrasound for one preparation and 0 to 10% after a
  changed preparation (lines 1600 to 1603).
- Conditions: as stated per case.
- Cannot do: strength alone does not predict the mechanism (lines 1577 to 1579, 1590 to 1592).
- Depends on: O1-33, O1-35.
- Place: section 2.5.4, lines 1557 to 1609.

## O1-37. Watching attrition: tests ranked by realism, sample size and time; small fast tests screen, large tests set design rates (X-029 catalyst-deactivation-review)
- What it is: attrition differs by reactor (particle-wall impacts in moving beds, particle-particle in fluidized
  beds), so "realistic attrition test methods should attempt to model reactor operation as closely as possible";
  the ideal test needs "only a small catalyst sample, a simple, inexpensive apparatus, and a few minutes" (lines 1610
  to 1617). Single-particle crushing tests are quick, but "properties of a single particle are rarely representative
  of those for the bed" and are hard to relate to abrasion (lines 1617 to 1620). A realistic air-jet test and a
  quicker jet-cup test "give comparable results" though their mechanisms differ (abrasion only against abrasion and
  fracture) (lines 1620 to 1628). Three small-scale methods give very similar size distributions for one catalyst;
  "these two small-scale methods are especially useful for screening of a series of catalysts to determine relative
  strength" (lines 1628 to 1637). "Nevertheless, the more realistic large-scale tests are probably needed for
  accurately determining design attrition rates"; because attrition in one process "initially involves fracture of
  weak agglomerates followed by abrasion of strong agglomerates", the size distribution of fines must be collected
  "as a function of time in order to define which mechanism (or mechanisms) operates at startup as well as in the
  steady-state process. Because the mechanism may be time dependent, rapid, small-scale tests may produce misleading
  results" (lines 1638 to 1644). No laboratory test yet simulates large slurry bubble-column reactors (lines 1645 to
  1647).
- Law: none stated.
- Sizes: air-jet test about 50 g and about 20 h; jet-cup 5 g and about 1 h; ultrasonic 10 g and 30 min (lines 1622
  to 1629); laboratory slurry tests over several days; attrition resistance rose with metal loading from 10 to 40
  wt% (lines 1648 to 1651).
- Conditions: agreement among small tests holds for laboratory-scale slurry reactors (lines 1633 to 1636).
- Cannot do: small fast tests cannot give design rates for a full-scale process and may mislead when the mechanism
  changes with time (lines 1638 to 1644); no test exists for large slurry bubble columns (lines 1645 to 1647).
- Depends on: O1-36.
- Place: section 2.5.4, lines 1610 to 1654.

## O1-38. Four routes to attrition resistance (X-029 catalyst-deactivation-review)
- What it is: knowledge of mechanism, the strength-to-attrition relation and test data are used to design resistant
  catalysts; four alternatives: stronger agglomerates by preparation; binders; a porous but strong coating or matrix;
  chemical or thermal tempering to put the exterior in compression "while preventing significant sintering of or
  phase changes in the porous interior" (lines 1656 to 1671). Preparation steps are passed over.
- Law: none stated.
- Sizes: a binder raised one agglomerate's strength "from 0.1 to 3 MPa" (lines 1662 to 1663).
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O1-34, O1-35.
- Place: section 2.5.5, lines 1655 to 1672.

## O1-39. The summary: which mechanisms are slow or fast, and which are reversible (X-029 catalyst-deactivation-review)
- What it is: causes are threefold (chemical, mechanical, thermal); mechanisms fall into five areas (chemical
  degradation including volatilisation and leaching, fouling, mechanical degradation, poisoning, thermal
  degradation) (lines 1674 to 1677). "Poisoning and thermal degradation are generally slow processes, while fouling
  and some forms of chemical and mechanical degradation can lead to rapid, catastrophic catalyst failure. Some forms
  of poisoning and many forms of fouling are reversible; hence, reversibly poisoned or fouled catalysts are
  relatively easily regenerated. On the other hand, chemical, mechanical, and thermal forms of catalyst degradation
  are rarely reversible" (lines 1677 to 1682).
- Law: none stated.
- Sizes: none stated.
- Conditions: "generally" (line 1678).
- Cannot do: none stated.
- Depends on: O1-1 to O1-38.
- Place: section 2.6, lines 1673 to 1682.

## Section 3: prevention of catalyst decay (lines 1683 to 2376)

Tables 18 and 19 are partly garbled in extraction (columns interleaved). They and the text give process and
preparation measures; those are recorded below only as the principle each measure acts through, with sizes; the
measures themselves (feed treatments, additives, preparation steps, regeneration conditions) are passed over.

## O1-40. Observed activity as a product of three factors; each mechanism hits one or more (X-029 catalyst-deactivation-review)
- What it is: "It is often easier to prevent rather than cure catalyst deactivation" (line 1684). Activity is
  defined by the observed site-based rate constant, the product of active site density, intrinsic site rate
  constant and effectiveness factor; "Loss of catalytic activity may be due to a decrease in any of the three
  factors" (lines 1692 to 1697). Poisoning removes sites (and can lower intrinsic activity of neighbours); sintering
  removes sites by crystallite growth; fouling removes sites and plugs pores, lowering effectiveness; "all of the
  mechanisms, however, can effect a decrease in the number of catalytic sites" (lines 1698 to 1708).
- Law: equation (4), "kobs kintr" with the Greek symbols lost: kobs = (site density) x kintr x (effectiveness
  factor) as stated in words at lines 1693 to 1695; for poisoning the site density falls as "= 0(1 - )", i.e. site
  density equals its initial value times (1 minus the fraction of sites poisoned) (lines 1700 to 1701).
- Sizes: Table 16 (lines 1709 to 1726), rapidity and reversibility per mechanism: chemical degradation, varies, not
  reversible; fouling, fast, reversible; mechanical degradation, varies, not reversible; poisoning, slow, usually
  reversible; thermal degradation and sintering, slow, sometimes reversible; vaporization and leaching, fast,
  sometimes reversible. (Footnote a: "Generally".) Which of the three factors each lowers is marked with symbols
  that did not survive extraction.
- Conditions: footnotes: sintering may raise or lower intrinsic activity if the reaction is structure-sensitive;
  support sintering may collapse pores or raise average pore diameter (lines 1723 to 1726).
- Cannot do: none stated.
- Depends on: O1-26, O1-39.
- Place: section 3, lines 1683 to 1726.

## O1-41. Catalyst life: from seconds to fifteen years, often set by several mechanisms; an upset can cut it from years to hours (X-029 catalyst-deactivation-review)
- What it is: in large plants "the economic return on this investment may depend on the catalyst remaining
  effective over a period of up to 3-5 years", particularly where deactivation is irreversible or only partly
  reversible (lines 1729 to 1733). "in many processes more than one mechanism limits catalyst life" (lines 1734 to
  1735). "great care must be exercised in protecting the catalyst in any process from process upsets (e.g.,
  temperature runaway, short-term exposure to impure feeds, or changes in reactant composition) that might reduce
  typical catalyst life by orders of magnitude, e.g., from years to hours" (lines 1737 to 1740). "While complete
  elimination of catalyst deactivation is not possible, the rate of damage can be minimized ... through
  understanding of the mechanisms" (lines 1813 to 1815).
- Law: none stated.
- Sizes: catalyst inventory "tens of millions of dollars" (lines 1729 to 1730); lifetimes "from 10-6 to 15 years"
  (line 1736). Table 17 (lines 1742 to 1811, columns interleaved, so pairings are given only where the extraction
  keeps them together): synthetic zeolites in fluidized catalytic cracking 0.000002 years with "Very rapid coking,
  continuous regeneration"; platinum alloys in catalytic reforming 0.01 to 0.5 years with "Coking, frequent
  regeneration"; copper chlorides in fluidized-bed oxychlorination 0.2 to 0.5 years, "Loss by attrition"; Pt-Rh
  gauze in ammonia oxidation 0.1 to 0.5 years, surface roughness and loss of platinum; the long-lived entries
  (ammonia synthesis and others) 5 to 10 or 10 to 15 years with "Slow sintering" or "Slow poisoning".
- Conditions: none stated.
- Cannot do: elimination of deactivation is not possible (line 1813).
- Depends on: O1-39.
- Place: section 3.1, lines 1727 to 1822.

## O1-42. Prevention matched to mechanism: cause, then the lever that acts on it (X-029 catalyst-deactivation-review)
- What it is: prevention is "possible through control of catalyst properties, process conditions (i.e.,
  temperatures, pressures), feedstock impurities, methods of contacting, and process design" (lines 1815 to 1817).
  Table 18 (lines 1825 to 1901) pairs each mechanism and cause with methods. In principle, as far as the garbled table
  allows: oxidation of metal by oxidants or product water: remove the oxidant, limit conversion or stage the
  reactors; solid-state reaction: avoid the favouring conditions, choose noninteracting components; overreduction:
  stabilise the oxidation state; carbon from gas-phase radicals: avoid radicals, minimise free space, traps,
  diluents, gasifying agents; carbon on surfaces: avoid precursor accumulation, raise gasification, change ensemble
  size, lower dispersion, recycle inerts; massive coke: large pores, large pellets; crushing and attrition: lower
  porosity, stronger bonding, binders, tempering, avoid turbulent shear, cavitation, thermal stress and density
  changes; poisoning: purify the feed or use a guard bed, additives that take the poison, conditions that weaken
  its adsorption, pore structure and mass-transfer regimes that keep it off active sites, a coating as a diffusion
  barrier; sintering: limit temperature while removing heat, thermal stabilisers, avoid water.
- Law: none stated.
- Sizes: none stated in Table 18.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O1-40.
- Place: section 3.1, lines 1813 to 1901.

## O1-43. Measured cases of prevention, including the cycle time between regenerations as an operating variable and damage done during regeneration (X-029 catalyst-deactivation-review)
- What it is: Table 19 (lines 1902 to 2151) gives representative results by mechanism. Items about the cycle and
  its end: for staged dehydrogenation reactors with "Permanent loss of catalytic activity by sintering at high
  reaction temperatures", the method is to "Optimize the operation of staged catalytic reactors (cycle time between
  regenerations, temperature, and composition of the feed as variables) while placing a limit on the upper
  temperature" (lines 2108 to 2111). In fluid catalytic cracking, loss of crystallinity and area occurs "during
  high-temperature ... regeneration in steam/air", and one method is to "Limit steam partial pressure during
  regeneration" (lines 2118 to 2123). In catalytic reforming the problem listed includes "thermal degradation of
  catalyst during regeneration" (lines 1958 to 1961). In three-way catalysts "multilayer strategies (up to 6
  layers) are used to prevent undesirable interactions between different components" (lines 1910 to 1912). One
  method trades activity for life: treatment that "decreases activity but improves life of zeolites" (lines 2036 to
  2037).
- Law: none stated.
- Sizes: 100 ppb of two nitrogen poisons poison a cobalt slurry catalyst "within 4 days"; removal to "less than 50 ppb
  total" (lines 2059 to 2060); regeneration in fluid cracking at 650 to 760 deg C, 3 atm (lines 2122 to 2123);
  dehydrogenation sintering at 550 to 650 deg C (line 2110); steam reforming sintering at 800 to 1000 deg C in 20 atm
  steam, answered by a rugged carrier of about 5 m2/g (lines 2125 to 2126); combustion catalysts: exhaust 1000 to
  1100 deg C, reaction up to 1400 deg C, active phase decomposes above 800 deg C followed by rapid sintering, kept
  below 1000 deg C (lines 2089 to 2101).
- Conditions: as stated per case.
- Cannot do: none stated.
- Depends on: O1-42.
- Place: section 3.1, Table 19, lines 1902 to 2151.

## O1-44. Preventing chemical degradation by staging: limit conversion where the damaging product accumulates (X-029 catalyst-deactivation-review)
- What it is: oxidation of the active phase, overreduction, and reaction with carrier or promoter "can be minimized
  or prevented by careful catalyst and process design" (lines 2154 to 2156). Examples: separating components into
  layers so they cannot react; in a synthesis where product water oxidises the catalyst, "a two- or three-stage
  process in which product steam is moderated in the first stage by limiting conversion and in subsequent states by
  interstage removal of water" (lines 2156 to 2164).
- Law: none stated.
- Sizes: none stated.
- Conditions: none stated.
- Cannot do: none stated.
- Depends on: O1-27, O1-30.
- Place: section 3.2, lines 2153 to 2164.

## O1-45. Preventing fouling: keep gasification ahead of formation; prevent onset, because once begun it is fast (X-029 catalyst-deactivation-review)
- What it is: most methods rest on "one important fundamental principle: carbon or coke results from a balance between
  the reactions that produce atomic carbon or coke precursors and the reactions of these species with H2, H2O, or O2
  that remove them from the surface. If the conditions favor formation over gasification, these species accumulate
  on the surface and react further to form less active forms of carbon or coke" (lines 2168 to 2174). Means vary with
  where formation happens (gas, surface, bulk) and the active phase (lines 2175 to 2187). Carbon formation needs a
  larger ensemble of surface atoms than the wanted reaction, so modifiers that shrink ensembles suppress carbon while
  keeping the reaction (lines 2184 to 2195). Lowering acidity lowers coking on oxides; one such step "decreases their
  activities but improves catalyst life" (lines 2206 to 2208). Bed and pellet geometry and transport regimes decide
  whether coke sits outside or inside the pellet; large pores and strong large pellets delay plugging (lines 2218 to
  2222). "in view of the rapidity at which coke and carbon can deposit on, plug, and even destroy catalyst particles,
  the importance of preventing the onset of such formation cannot be overemphasized" (lines 2223 to 2225). In naphtha
  reforming, conditions are "a compromise" between pressure high enough to gasify coke precursors and low enough to
  favour the wanted reactions; coke-resistant catalysts let processes move from fixed beds with nonregenerated
  catalyst to "slowly moving-bed, continuously regenerated units", with "substantial economic benefits" (lines 2226 to
  2242).
- Law: the balance of formation against gasification, as in O1-14 (lines 2168 to 2174).
- Sizes: a catalyst with 0.3% of a noble-metal modifier "loses no activity over 4000 h", the unmodified one "about 5%
  of its initial activity" (lines 2195 to 2197); reforming pressure moved from 35 bar to 3.5 bar (lines 2240 to 2241);
  evolution "over the past two to three decades" (lines 2239 to 2240).
- Conditions: the modifier insight depends on the ensemble needed for the wanted reaction being smaller than that for
  graphite (lines 2193 to 2195).
- Cannot do: none stated.
- Depends on: O1-14, O1-15.
- Place: section 3.3, lines 2165 to 2242.

## O1-46. Preventing poisoning: remove upstream, sacrifice cheap material at the entrance, confine the poison to the shell, stage the reaction (X-029 catalyst-deactivation-review)
- What it is: since poisoned catalysts "are generally difficult or impossible to regenerate", poisoning "is best
  prevented by removal of impurities from the feed to levels that will enable the catalyst to operate at its optimal
  lifetime" (lines 2244 to 2246). Further routes: selectively poison an unwanted metal that would otherwise make coke
  (lines 2253 to 2255); a guard bed or a graded bed "with inexpensive, low-activity [catalyst] at the top (bed
  entrance) and expensive, high-activity catalyst at the bottom", with pore size decreasing through the stages
  (Figure 33) (lines 2256 to 2264); deposit coke before the metals so the metal deposits can be removed in
  regeneration (lines 2259 to 2260); conditions that weaken poison adsorption, or "mass-transfer-limiting regimes that
  limit deposits to the outer shell of the catalyst pellet, while the main reaction occurs uninterrupted on the
  interior"; placement of the active material "(e.g., uniformly or in an eggshell or egg yolk pattern) can
  significantly influence the life" (lines 2265 to 2270). Process design: run a first stage with the sensitive
  catalyst only to "a moderately high conversion", then finish in a second stage on a catalyst "not sensitive to" the
  poisoning products, instead of costly separation and recycle (lines 2271 to 2282). Catalyst design: a coating whose
  pore size admits the small reactant molecules and blocks larger poison molecules (lines 2283 to 2290). Traps or
  "getters" act "as sacrificial stoichiometric reactants"; they "can extend the catalyst life, but because they are not
  catalytic as they perform, they are necessarily temporary agents if the poison remains in the feed" (lines 2292 to
  2297).
- Law: none stated.
- Sizes: sulfur in the feed below 0.1 ppm "to ensure a catalyst lifetime of 1-2 years" in two base-metal processes
  (lines 2247 to 2249); second stage to "above 95% conversion" (lines 2280 to 2281).
- Conditions: the getter extends life only for a bounded amount of poison (lines 2296 to 2297).
- Cannot do: a getter cannot protect indefinitely while poison keeps arriving (lines 2296 to 2297).
- Depends on: O1-5, O1-6, O1-9.
- Place: section 3.4, lines 2243 to 2297.

## O1-47. Preventing sintering: stay below 0.3 to 0.5 of the melting point, keep water out, separate components (X-029 catalyst-deactivation-review)
- What it is: "Since most sintering processes are irreversible or are reversed only with great difficulty, it is
  important to choose reaction conditions and catalyst properties that avoid such problems" (lines 2299 to 2300).
  "Metal growth is a highly activated process; thus, by choosing reaction temperatures lower than 0.3-0.5 times the
  melting point of the metal, rates of metal sintering can be greatly minimized" (lines 2300 to 2302); one way to run
  cooler is to maximise activity and surface area of the active phase (lines 2303 to 2304). Water vapour accelerates
  support crystallisation, so it is minimised at high temperature (lines 2305 to 2309). Stabilisers lower sintering
  rates and affect selectivity "generally positively ... and always through extending the productive life" (lines 2310
  to 2315). Design principles for high-temperature catalysts: stable supports; an active phase that binds strongly to
  the support; "multilayer strategies and/or diffusion barriers to prevent thermally induced solid-state reactions ...
  and to moderate the rate of highly exothermic" oxidations (lines 2319 to 2330). Closely spaced nanoparticles "are
  thermodynamically unstable on the surface and undergo rapid sintering"; encapsulation approaches "have met with
  varying degrees of success" (lines 2342 to 2348).
- Law: rule of thumb, reaction temperature below 0.3 to 0.5 Tmp (lines 2301 to 2302).
- Sizes: diffusion-barrier coat 50 to 80 micrometres thick (lines 2339 to 2340).
- Conditions: none stated.
- Cannot do: encapsulation results vary (lines 2346 to 2347).
- Depends on: O1-22, O1-23.
- Place: section 3.5, lines 2298 to 2348.

## O1-48. Preventing mechanical degradation: tough materials, strong bonding, and processes without shear, thermal cycling or density changes (X-029 catalyst-deactivation-review)
- What it is: "relatively few studies have focused on this topic" (line 2350). Catalyst design: supports and coatings
  of high fracture toughness; strong bonding of primary particles; porosity minimised "(or rather optimize[d])";
  binders for plastic deformation (lines 2352 to 2356). Process design minimises "(1) highly turbulent shear flows or
  cavitation ..., (2) large thermal gradients or thermal cycling leading to thermal stresses, and (3) formation of
  chemical phases of substantially different densities or formation of carbon filaments" (lines 2357 to 2361).
  "Increasing attrition resistance is apparently correlated with increasing density" (lines 2368 to 2369).
  Preparation details for slurry-reactor catalysts (lines 2363 to 2376) are passed over.
- Law: none stated.
- Sizes: 2000 to 3000 ppm of an additive improves one support's attrition resistance (lines 2366 to 2367); fines
  defined as particles under 11 micrometres in jet-cup tests of 70 micrometre particles (lines 2374 to 2376).
- Conditions: none stated.
- Cannot do: few studies (line 2350).
- Depends on: O1-33, O1-34, O1-37.
- Place: section 3.6, lines 2349 to 2376.

## Sections 4 (rest) and 5: regeneration, the two case studies, the summary (lines 2487 to 3247)

K8 read the opening of section 4 (lines 2377 to 2486, which include the first rows of Table 20). The rest of Table
20 (lines 2487 to 2620) and Table 22 (lines 3052 to 3063) are regeneration recipes (agents, temperatures, steps) and
are passed over; so are the rejuvenation and regeneration steps of sections 4.3.3.5.1 and 4.3.3.7 (lines 2920 to
2969) and the patents of Table 23 (lines 3093 to 3135). What is written below is how the end of a cycle is watched,
decided and costed, what is recovered, and what a regeneration itself damages.

## O1-49. What regeneration itself damages (X-029 catalyst-deactivation-review)
- What it is: several rows of Table 20 record harm done by the treatment: a spinel "observed after burn off" (lines
  2544 to 2545); a regeneration atmosphere chosen because the usual one forms "catalyst-damaging products such as
  steam" (lines 2555 to 2559). Removing less reactive, more graphitic carbon may need temperatures "as high as
  700-900 deg C ..., conditions, of course, that result in catalyst sintering" (lines 2635 to 2637). "One of the key
  problems in air regeneration is avoiding hot spots or overtemperatures which could further deactivate the
  catalyst"; the combustion is controlled by starting with a low oxidant concentration and raising it "with
  increasing carbon conversion" (lines 2642 to 2645). For a sulfur-poisoned base metal, treatment that removes the
  sulfur needs temperatures "that would cause sintering of most high-surface-area nickel catalysts" (lines 2670 to
  2672); hydrogen treatment is "impractical because (1) adsorption of sulfur is reversible only at high temperatures
  at which sintering rates are also high and (2) rates of removal ... are slow even at high temperature" (lines 2684
  to 2687); noble-metal regeneration in air "is frequently attended by sintering" (lines 2682 to 2683). Repeated
  regeneration may leave promoters behind: some "tend to segregate and lose their promotion effect" (lines 3216 to
  3220).
- Law: none stated.
- Sizes: 700 to 900 deg C for the less reactive carbon (line 2636); sulfur removal "up to 80%" at 700 deg C from
  low-area catalysts only (lines 2665 to 2666, 2670).
- Conditions: the damage depends on the deposit's reactivity, which falls as deposits age (O1-12, O1-17).
- Cannot do: a regeneration that removes the deposit cannot always avoid adding thermal damage (lines 2635 to 2637,
  2670 to 2672).
- Depends on: O1-12, O1-17, O1-20.
- Place: section 4, Table 20 and sections 4.1 and 4.2, lines 2487 to 2687 and 3216 to 3220.

## O1-50. Removing carbon: relative rates by agent, faster when the catalyst itself catalyses removal, time scales by reactivity (X-029 catalyst-deactivation-review)
- What it is: the temperature needed to gasify deposits at a reasonable rate "varies with the type of gas, the
  structure and reactivity of the carbon or coke, and the activity of the catalyst" (lines 2624 to 2626). Rates "are
  greatly accelerated by the same metal or metal oxide catalysts upon which carbon or coke deposits" (lines 2631 to
  2632). Because catalysed removal by oxygen "is generally very rapid at moderate temperatures", industry
  regenerates carbon-fouled catalysts in air (lines 2638 to 2641).
- Law: relative uncatalysed gasification rates at 10 kN/m3 and 800 deg C: "O2 (105) > H2O (3) > CO2 (1) > H2 (3 x
  10-3)" (10^5 and 3 x 10^-3, exponents flattened in extraction); this "does not apply in general for other conditions
  and for catalyzed reactions", but "the order of decreasing reaction rate of O2 > H2O > H2 can be generalized" (lines
  2626 to 2630).
- Sizes: reactive carbon from one reaction is removed "over a period of a few hours" by one agent and "over a period
  of 15-30 min" by another (lines 2633 to 2635); a slurry-phase catalyst "may lose 50% activity during reaction over a
  period of a few days" and can be rejuvenated in place (lines 2496 to 2501).
- Conditions: reactive against graphitic carbon (lines 2633 to 2637).
- Cannot do: none stated.
- Depends on: O1-12, O1-49.
- Place: section 4.1 and Table 20, lines 2490 to 2501 and 2623 to 2641.

## O1-51. Burn-off moves inward as a shrinking shell, set by transport (X-029 catalyst-deactivation-review)
- What it is: "Because coke burn-off is a rapid, exothermic process, the reaction rate is controlled to a large extent
  by film heat and mass transfer. Accordingly, burn-off occurs initially at the exterior surface and then progresses
  inward, with the reaction occurring mainly in a shrinking shell consistent with a 'shell-progressive' or
  'shrinking-core' model" (lines 2650 to 2653). Burn-off rate data can be fitted to coking transport models (parallel
  or series fouling) (lines 2653 to 2655). In one study "the burning rate was found to be independent of initial coke
  level, coke type, and source of catalyst" (lines 2655 to 2657); in another the kinetics "are strongly dependent on the
  nature of the coke" and "slowed by strong binding of coke to acid sites" (lines 2551 to 2554).
- Law: the shell-progressive (shrinking-core) model, named, not written out (lines 2652 to 2653, Figure 36).
- Sizes: none stated.
- Conditions: holds where burn-off is fast and exothermic so that transport controls (line 2650).
- Cannot do: the two cited findings on dependence on coke type disagree (lines 2551 to 2554 against 2655 to 2657).
- Depends on: O1-50.
- Place: section 4.1, lines 2650 to 2660; Table 20 lines 2551 to 2554.

## O1-52. Regenerating a poisoned catalyst: the poison returns if it is buried rather than removed (X-029 catalyst-deactivation-review)
- What it is: regeneration of sulfur-poisoned base metals in air or oxygen "has been largely unsuccessful": the
  sulfur is converted to a form that is turned back into the sulfide when the catalyst is reduced (lines 2673 to
  2676). At very low oxygen pressure "the oxidation of sulfur to SO2 occurs more rapidly than the formation of nickel
  oxide, while at atmospheric pressure the converse is true, i.e., the sulfur or sulfate layer is rapidly buried in a
  nickel oxide layer. In the latter circumstance, the sulfur atoms diffuse to the nickel surface during reduction,
  thereby restoring the poisoned surface" (lines 2678 to 2682). Converting an adsorbed poison to a shielded form makes
  it less toxic without removing it; this has "somewhat limited application" (lines 2688 to 2691). In one
  liquid-phase case the poisoned catalyst was regenerated periodically (Figure 37).
- Law: a race of two rates (poison oxidation against metal oxidation) decides whether the poison leaves or is buried
  (lines 2678 to 2681).
- Sizes: "regeneration every 5-10 days successfully maintains the catalytic conversion ... around 25% (a value only
  slightly less than that observed for reaction in distilled water)" (lines 2697 to 2699).
- Conditions: the poison in that case was produced continuously by bacteria in the feed water (lines 2694 to 2696).
- Cannot do: most poisoned catalysts are "generally difficult or impossible to regenerate" (line 2245).
- Depends on: O1-6, O1-49.
- Place: section 4.2, lines 2661 to 2702.

## O1-53. The same duty in two placements: a dirty position with short life and regeneration, or a clean position with long life, no regeneration and an energy cost (X-029 catalyst-deactivation-review)
- What it is: in selective catalytic reduction of NOx in coal-fired boilers the catalyst can sit before the dust and
  sulfur removal (high dust unit) or after it (tail end unit) (lines 2758 to 2764). The high-dust position gets the
  ideal temperature but suffers "erosion, fouling, and poisoning by fly ash thereby limiting its useful life to about
  3-4 years", needs large channels that limit active catalyst per volume, and needs a low-activity catalyst to limit a
  side reaction (lines 2765 to 2772). The tail-end position allows "a smaller volume of high activity catalyst with
  small diameter channels" and "catalyst life is substantially extended" but the gas must be reheated (lines 2774 to
  2781). "Given the long life of the TEU catalyst, no regeneration is necessary. However, regeneration of the HDU
  catalyst is highly desirable, since the regeneration cost is significantly lower than the cost of a new catalyst"
  (lines 2782 to 2784). The reaction runs "within a narrow temperature window of 300-400 deg C"; side reactions grow
  above 400 deg C (lines 2735 to 2745).
- Law: none stated.
- Sizes: high-dust life about 3 to 4 years; tail-end 15 to 20 years (lines 2768, 2777); scrubber outlet about 120 deg C
  reheated to at least 200 to 250 deg C; reheating by 100 deg C costs "as much as 4-6% of the boiler capacity, unless a
  regenerative heat exchanger is used"; tail-end catalyst runs at 200 to 290 deg C against 300 to 400 (lines 2777 to
  2781). Scale: about 300 GW of coal-boiler SCR worldwide; reduction targets of 80 to 90% reachable "in general, only"
  with catalytic after-treatment, combustion changes giving 30 to 60% (lines 2720 to 2727). Catalyst: 1 wt% active
  oxide, 10 wt% (or 6 wt%) promoter oxide on a 60 to 80 m2/g support (lines 2746 to 2747).
- Conditions: the dusty position is the one more used in the U.S., the clean one in Europe and Japan (line 2764).
- Cannot do: none stated.
- Depends on: O1-54.
- Place: sections 4.3.1 and 4.3.2, lines 2704 to 2785.

## O1-54. Watching the decline: activity k/k0 against time, a compensating operating variable, and the threshold at which the plant acts (X-029 catalyst-deactivation-review)
- What it is: four causes of SCR deactivation: fouling or masking by ash components or a deposited salt; chemical
  poisoning by elements from lubricants or fuel; hydrothermal sintering of the support, "especially as a result of
  high-temperature excursions"; abrasion or erosion by fly ash (lines 2790 to 2796). Ash erosion, fouling and certain
  poisons are specific to the hot, dusty position and account for its shorter life (lines 2797 to 2799). Activity is
  tracked as k/k0 against time (Figure 39a); the plant compensates with the reductant-to-NO ratio, held where the
  escaping reductant stays under a target (Figure 39b) (lines 2803 to 2812). Salt deposition depends on temperature
  and two gas concentrations and is likelier at lower temperatures (lines 2800 to 2803). "Ultimately, however, extra
  catalyst volume is typically added to SCR reactors to extend periods between catalyst replacements" (lines 2826 to
  2827). Deactivation in one coal class occurs "principally by masking of catalyst layers and plugging of catalyst
  pores", and mineral poisons "do not penetrate deep into catalyst pores ... unless plant conditions cause moisture to
  condense on the catalyst" (lines 2838 to 2844). Its type and extent depend on "operating conditions, fuel type,
  catalyst geometry, shut-downs for boiler maintenance" (lines 2837 to 2838).
- Law: none stated (activity defined as k/k0, line 2812).
- Sizes: typical lives 2 to 7 years; 2 to 4 years in the dusty position (lines 2788, 2799). "20% of the initial catalyst
  activity is lost in about 14,000 h (1.6 years); however, the plant will not shut down until 50-60% of the initial
  activity has been lost (around 3-4 years)" (lines 2805 to 2807). Escaping reductant target 2 to 5 ppm ("2 is highly
  preferred"), ratio held near 0.8, NO conversion then about 88% (lines 2808 to 2810). A scavenging mineral in the ash
  helps up to 3% and harms above it (lines 2818 to 2823). Salt fouling minimised above about 230 deg C, a side reaction
  below 350 deg C (lines 2823 to 2825). Channels plug after "several thousand hours"; plugging avoided with cell width
  "at or above 7 mm" (lines 2832 to 2834).
- Conditions: pilot data from one boiler type and one coal class (lines 2803 to 2806).
- Cannot do: none stated.
- Depends on: O1-11, O1-1.
- Place: section 4.3.3.1, lines 2786 to 2844.

## O1-55. Layered replacement: replace everything at the threshold, or one layer at a time from the top (X-029 catalyst-deactivation-review)
- What it is: an SCR unit is "a series of two to four catalyst layers (three is most common ...)" with downward flow;
  "A layer of fresh catalyst can be added as catalyst performance declines over time" (lines 2846 to 2848). Both
  replacement schemes use "the relative activity or design activity level, a parameter that is usually defined as the
  ratio of NOx conversion at any time divided by that produced by the fresh catalyst" (lines 2849 to 2851). "Once the
  NOx reduction performance declines to the minimum design activity level ..., the catalyst can either be replaced
  entirely (simultaneous replacement scheme) or one layer can be replaced at a time (sequential replacement scheme),
  usually beginning at the top and working down" (lines 2851 to 2854). "The sequential method results in increased
  overall catalyst life (on a per-volume-replaced basis), while annual replacement cost would be 60% lower for the
  simultaneous scheme"; "optimal, cost-effective design of an SCR unit requires considering both the initial capital
  and annual costs" (lines 2854 to 2858).
- Law: relative activity = conversion at time t / conversion of fresh catalyst (lines 2850 to 2851); act when it
  reaches the minimum design activity level.
- Sizes: minimum design activity level "typically 65-75% of fresh activity" (line 2852); Figure 42: "Replace One Layer
  Every 10,000 hrs" against "Replace All Layer Every 20,000 hrs" over 0 to 50,000 h at constant catalyst volume (lines
  2862 to 2871); annual replacement cost 60% lower for simultaneous (line 2856). Operating experience: lives of 3 to 4
  years at overall efficiencies of 75 to 90%; "Catalyst replacement or regeneration was typically required within 2-3
  years and catalyst replacement times varied from 2-7 days"; pressure drop 0.8 to 15 cm of water, lower for plates
  than monoliths (lines 2872 to 2879). Main operating costs: replacement, shutdown for replacement, and derating from
  pressure drop (lines 2874 to 2876).
- Conditions: "Operating experience ... has been better than anticipated" (line 2872).
- Cannot do: none stated.
- Depends on: O1-54.
- Place: section 4.3.3.2, lines 2845 to 2879.

## O1-56. Three grades of renewal, with what each recovers and when each is done (X-029 catalyst-deactivation-review)
- What it is: "Deactivated catalysts may be cleaned, rejuvenated, and/or regenerated" (line 2887). Cleaning removes
  physical restrictions (plugged channels, loose dust), "easily removed in situ" (lines 2887 to 2890). Rejuvenation:
  "relatively mild treatments that remove catalyst poisons or foulants inside the catalyst pores and restore part of
  the catalytic activity; these treatments are often done in situ or on-site ... activity is partly recovered, but
  none is added" (lines 2890 to 2894). Regeneration: "the off-site, complete restoration of catalytic activity through
  a series of relatively sophisticated treatments, some of which remove not only poisons and foulants, but also a
  part or much of the active catalytic materials from the support; hence, regeneration also involves restoration of
  the catalytically active materials bringing the catalyst to its original state or one of even higher activity"
  (lines 2894 to 2898). "SCR catalysts are routinely and regularly cleaned or 'blown out' during operation, while
  rejuvenation or regeneration is typically done after approximate 50-60% of the initial activity of the catalyst has
  been lost" (lines 2898 to 2900). In-situ rejuvenation came first; off-site regeneration "is now the predominant
  practice because of its greater effectiveness" (lines 2900 to 2902). Fouling by ash is cleared by purging channels
  during operation (lines 2831 to 2832).
- Law: none stated.
- Sizes: action threshold 50 to 60% of initial activity lost (line 2899); rejuvenation "only partial (up to 85%)
  recovery of the original activity"; regeneration "full recovery of activity--sometimes greater than the fresh
  catalyst activity" (lines 3031 to 3033). Rejuvenation effectiveness "varies significantly" (lines 2918 to 2919).
- Conditions: for patents of more elaborate on-site methods "no examples are provided ... it is unclear to what extent
  and under what conditions the more sophisticated methods were used" (lines 2936 to 2938).
- Cannot do: rejuvenation adds no active material (line 2894).
- Depends on: O1-54.
- Place: sections 4.3.3.3 to 4.3.3.4 and 4.3.4, lines 2881 to 2902, 2918 to 2919, 2936 to 2938, 3029 to 3033.

## O1-57. The choice between rejuvenating and regenerating, and the management cycle around it (X-029 catalyst-deactivation-review)
- What it is: rejuvenating "may be more cost-effective than regenerating, if the catalyst is fairly new or the SCR
  system does not operate year around"; otherwise the choice "depends largely on economics": "(1) the plant's
  dispatch economics, including transportation costs; (2) length of catalyst service; (3) costs of removing and
  replacing the catalyst; (4) the impact of the fuels combusted ...; and (5) the location of the catalyst in the plant"
  (lines 2904 to 2912). A comprehensive management approach includes "(1) strategies for extending catalyst life and
  reusability and planning for catalyst removal/rotation to coincide with power plant outages; (2) catalyst inspection
  and testing before and following regeneration with replacement of badly damaged catalyst which is unregenerable";
  (3) off-site treatment; (4) a final drying step (lines 2944 to 2953). In the leading off-site process, elements
  from incoming modules "are inspected and analyzed; results of the analysis provide a basis for determining the
  precise protocol for treatment, i.e., the number and order of processing steps" (lines 2978 to 2980); the catalyst
  is inspected again before shipment (line 2984). Guarantees cover "complete removal of blinding layers, catalyst
  activity (typically higher after regeneration), SO2 to SO3 conversion rate (typically lower), mechanical stability
  (the same), and deactivation rate (the same) such that all properties of the regenerated catalyst are as good or
  better than the new catalyst" (lines 2984 to 2987).
- Law: none stated (a list of factors).
- Sizes: off-site regeneration in the U.S. dates from about 1997 development; "13 years of experience" for the leading
  firm; development of off-site processes "largely over the past 10-15 years" (lines 2971 to 2976, 3034 to 3036).
- Conditions: seasonal operation and catalyst age shift the choice to rejuvenation (lines 2904 to 2906).
- Cannot do: badly damaged catalyst is "unregenerable" and is replaced (lines 2948 to 2949).
- Depends on: O1-56.
- Place: sections 4.3.3.5, 4.3.3.6, 4.3.3.8, lines 2903 to 2912, 2944 to 2953, 2970 to 2991.

## O1-58. The cost of the end-of-cycle choice, and how many cycles a charge survives (X-029 catalyst-deactivation-review)
- What it is: Table 21 compares regenerating against buying new for one unit; removal, transport, shipping and
  installation are "Comparable"; the difference is purchase against regeneration price, plus disposal (lines 2992 to
  3027). "SCR catalysts can be regenerated from 3 to 7 times" (lines 3002 to 3003). "Because surface deposits are a
  primary deactivation mechanism, especially in HDU catalysts, extensive multi-step treatments are required, but
  rejuventation or regeneration appear to be a cost-effective method of catalyst management" (lines 3037 to 3039).
- Law: none stated.
- Sizes: a 500 MW unit with 650 m3 of catalyst in 450 modules, 150 per layer in 3 layers (217 m3 per layer); new
  catalyst $3500 to 4500 per m3 (2006); regeneration "approximately 60% of this price"; per layer $758,000 to $975,000
  new against $455,000 to $585,000 regenerated, saving $303,000 to $390,000 per layer or $910,000 to $1.2 million for
  three; with year-round operation and a three-year life, annual saving $300,000 to $600,000; disposal $50 to
  $2,000 per ton, up to $500,000 per layer (Table 21: $20,000 to $500,000 for new, 0 for regenerated) (lines 2992 to
  3027); regenerable 3 to 7 times (line 3003).
- Conditions: year-round operation and three-year life assumed for the annual figure (lines 2998 to 2999).
- Cannot do: none stated.
- Depends on: O1-55, O1-56, O1-57.
- Place: section 4.3.3.8 and Table 21, lines 2992 to 3027; section 4.3.4, lines 3029 to 3039.

## O1-59. Redispersion of a sintered metal: how much is recovered, and two models with their domains (X-029 catalyst-deactivation-review)
- What it is: in one process, metal clusters grow during service and "An important part of the catalyst
  regeneration procedure is the redispersion" (lines 3041 to 3044). Part of the dispersion returns during coke
  burning and more in the redispersion step (lines 3045 to 3047). Guidelines: heavy sintering or poisoning may need
  special procedures, "several successive" treatments if large crystallites formed (lines 3068 to 3070); introducing
  the oxidant into reactors "in parallel rather than in series results in a significant decrease in regeneration
  time" (lines 3071 to 3072); procedures for one metal and support "are not necessarily applicable to Pt on other
  supports or to other metals" (lines 3077 to 3078). "Recent literature demonstrates the need for understanding the
  detailed surface chemistry in order to successfully develop and improve redispersion processes" (lines 3086 to
  3088). Redispersion does not occur in a hydrogen environment; whether it occurs in oxygen without chlorine on the
  catalyst "remains controversial" (lines 3141 to 3143). Two models: "thermodynamic redispersion" (oxide molecules
  detach, migrate, anchor, then form monodisperse clusters on reduction) and "crystallite splitting" (an oxide scale
  stresses and splits the particle); "the crystallite splitting model is most applicable to the behavior of large
  crystallites and to all particles at relatively small regeneration times, while the thermodynamic migration model is
  useful for small particles and most particles after longer regeneration times" (lines 3148 to 3158). Treatment
  conditions (Table 22 and the guideline details) are passed over.
- Law: none stated.
- Sizes: 1 nm clusters grow to 5 to 20 nm crystallites in service (lines 3041 to 3042); dispersion D rises from 0.25 to
  0.51 during coke burning and from 0.51 to 0.81 during redispersion (lines 3045 to 3047); maximum increase in
  dispersion at about 550 deg C for two catalysts (lines 3140 to 3141).
- Conditions: depends on catalyst properties and temperature (lines 3137 to 3138).
- Cannot do: the procedure does not transfer between supports and metals (lines 3077 to 3082).
- Depends on: O1-20, O1-23.
- Place: section 4.4, lines 3040 to 3158.

## O1-60. Root-cause evaluation before choosing the regeneration: a case where the assumed mechanisms were wrong (X-029 catalyst-deactivation-review)
- What it is: for supported cobalt in Fischer-Tropsch synthesis, a synchrotron-based review analyses sintering,
  oxidation, aluminate formation, coking and carbide formation "and under what operating conditions each is
  important" (lines 3165 to 3169). Oxidation "primarily occurs on small (<2 nm) cobalt crystallites and at high partial
  pressures of water" (lines 3171 to 3172); it "is not an important deactivation route in catalysts with Co particles
  >~8 nm, which are typical in commercial" catalysts (lines 3184 to 3186). Water is believed to cause chemical-assisted
  sintering "especially at high partial pressures that occur at CO conversions above about 65%" (lines 3182 to 3183).
  Studies of single crystals and of catalysts from pilot plants under industrial conditions "concluded that contrary to
  prior hypotheses, neither formation of cobalt aluminates nor oxidation of the cobalt were significant deactivation
  mechanisms. In fact, extent of Co oxidation actually decreased with time on stream"; sintering and carbon deposition
  were the primary means, "roughly equal" in unpublished reports (lines 3189 to 3196). "both of these deactivation
  mechanisms could be largely reversed" by one oxidative treatment, which removes inactive carbon and redisperses the
  metal (mechanism identified by electron microscopy as the Kirkendall effect: hollow oxide shells that break into
  smaller crystallites on reduction) (lines 3196 to 3200). The authors' conclusion: "These results are significant
  because they show the power of careful evaluation of the root causes of deactivation in an important catalytic
  system and then show how proper choice of regeneration conditions can extend the life of the catalysts" (lines 3214
  to 3216).
- Law: none stated.
- Sizes: optimum crystallite size 6 nm for maximum turnover frequency, larger ones having the same surface activity
  (lines 3201 to 3203); regeneration "recovers ~95% of the fresh catalyst activity"; rate per mass nearly constant
  after regeneration, but on model catalysts the turnover-frequency rate "decreases by roughly 1/3" because smaller
  particles are produced (lines 3203 to 3208).
- Conditions: conclusions drawn from pilot-plant catalysts under industrial conditions plus single crystals (lines
  3189 to 3191).
- Cannot do: promoters may not be redispersed as completely as the metal over repeated regenerations (lines 3216 to
  3220); the exact water mechanism "is debated" (line 3183).
- Depends on: O1-31, O1-49, O1-59.
- Place: section 4.4.1, lines 3159 to 3220.

## O1-61. The review's three general principles (X-029 catalyst-deactivation-review)
- What it is: "(1) The causes of deactivation are basically of three kinds: chemical, mechanical, and thermal. The five
  intrinsic mechanisms ... vary in their reversibility and rates of occurrence. Poisoning and thermal degradation are
  generally slow, irreversible processes, while fouling with coke and carbon is generally rapid and reversible by
  regeneration" (lines 3224 to 3229). "(2) Catalyst deactivation is more easily prevented than cured" by feed
  purification, getters, minimising precursor formation, controlling rate regimes, and controlling temperature (lines
  3230 to 3238). "(3) Catalyst regeneration is feasible in some circumstances, especially to recover activity loss due
  to rapid coking or longer term deactivation associated with loss of active metal dispersion. Typically, regeneration
  or rejuvenation strategies are dictated by process or economic necessity to obtain desired process run lengths. Life
  cycle operating strategies are important considerations when evaluating catalyst regeneration/rejuvenation versus
  replacement decisions. Rejuvenation treatments can extend the useful life of catalysts" (lines 3240 to 3247).
- Law: none stated.
- Sizes: none stated.
- Conditions: principle (1) says poisoning is "generally slow, irreversible", where Table 16 marks poisoning
  "Usually" reversible (line 1719); the two places differ in the text itself.
- Cannot do: none stated.
- Depends on: O1-39, O1-40.
- Place: section 5, lines 3221 to 3247.
