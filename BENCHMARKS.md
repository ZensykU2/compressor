| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 5826185 | 0.15 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 39977128 | 0.45 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 4623139 | 0.12 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 10224169 | 0.19 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 5124476 | 0.08 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 8342138 | 0.10 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 4031559 | 0.07 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 16546808 | 0.21 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 6843532 | 0.11 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 25929144 | 0.38 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 7021594 | 0.08 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 3711325 | 0.06 | 662282 | 453260 | 454864 |

Order-0 is only the Minimum for a model without a brain. 
Who knows, what previously existed can better predict. 
After 'a' will always be 'b', thats costs almost 0 Bits.

Idee für Phase 4/5: PROB_BITS 12 → 16, dazu die genaue Multiplikation in 64 Bit. Erwartet: Gewinn bei nci/xml.

Learning rate 4:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 5959264 | 0.35 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 33483787 | 1.56 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 3841249 | 0.28 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 10426501 | 0.78 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 4648346 | 0.21 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 8336546 | 0.38 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 4010658 | 0.21 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 13196771 | 0.65 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 6849023 | 0.30 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 26067697 | 1.18 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 5604401 | 0.30 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 3296433 | 0.16 | 662282 | 453260 | 454864 |

Learning rate 2:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 6896923 | 0.35 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 38276014 | 1.55 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 4220713 | 0.27 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 12392248 | 0.77 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 5230136 | 0.22 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 9058014 | 0.38 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 4560976 | 0.20 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 14667583 | 0.66 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 7706530 | 0.32 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 29583263 | 1.27 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 6095484 | 0.30 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 3697414 | 0.16 | 662282 | 453260 | 454864 |

Learning rate 6:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 5784910 | 0.35 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 33281414 | 1.52 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 3984102 | 0.26 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 9968446 | 0.76 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 4657512 | 0.23 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 8344510 | 0.40 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 3942496 | 0.19 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 13310893 | 0.63 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 6713876 | 0.30 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 25596848 | 1.25 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 6010763 | 0.29 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 3258022 | 0.16 | 662282 | 453260 | 454864 |

Learning rate 8:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 5764557 | 0.36 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 33947734 | 1.60 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 4235753 | 0.27 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 10094670 | 0.81 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 4738888 | 0.24 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 8326353 | 0.39 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 3952036 | 0.21 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 13679545 | 0.69 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 6702937 | 0.35 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 25617010 | 1.35 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 6515657 | 0.31 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 3273201 | 0.17 | 662282 | 453260 | 454864 |


## Learning rate 4

ORDER 0:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 5959264 | 0.34 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 33483787 | 1.52 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 3841249 | 0.25 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 10426501 | 0.72 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 4648346 | 0.21 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 8336546 | 0.35 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 4010658 | 0.19 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 13196771 | 0.61 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 6849023 | 0.28 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 26067697 | 1.15 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 5604401 | 0.28 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 3296433 | 0.15 | 662282 | 453260 | 454864 |

ORDER 1:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 4524360 | 0.34 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 23451271 | 1.50 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 3080839 | 0.27 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 8351741 | 0.79 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 3423272 | 0.22 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 6658643 | 0.39 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 2242229 | 0.20 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 8603104 | 0.66 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 5222767 | 0.38 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 17275046 | 1.20 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 5488015 | 0.35 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 1702035 | 0.18 | 662282 | 453260 | 454864 |

ORDER 2:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 3601676 | 0.53 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 20460321 | 2.59 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2456201 | 0.38 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 5579625 | 1.02 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 3208630 | 0.47 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 3715708 | 0.71 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1634548 | 0.24 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 6273912 | 0.92 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 4888532 | 0.95 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 12240346 | 2.24 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 3926964 | 0.61 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 1021381 | 0.23 | 662282 | 453260 | 454864 |

ORDER 3:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 3084444 | 0.48 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 22512678 | 3.54 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2865411 | 0.44 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 4162532 | 0.84 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 3785600 | 0.51 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 3378843 | 0.79 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1474501 | 0.23 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 5946144 | 0.93 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 5355668 | 0.80 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 9716489 | 1.50 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 5592751 | 0.86 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 914140 | 0.18 | 662282 | 453260 | 454864 |

ORDER 4:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 3222438 | 0.69 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 24961048 | 4.23 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2946591 | 0.56 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 3105379 | 0.92 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 4311798 | 0.63 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 3675556 | 0.84 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1579650 | 0.28 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 6773458 | 1.14 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 5791945 | 0.95 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 9750453 | 2.11 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 6439131 | 1.15 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 991765 | 0.21 | 662282 | 453260 | 454864 |


IMPROVED MODEL ORDER 2:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 3574568 | 0.47 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 20457787 | 3.34 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2464859 | 0.38 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 5568482 | 0.90 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 3009603 | 0.45 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 3656051 | 0.62 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1615833 | 0.25 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 6269379 | 1.11 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 5007706 | 0.85 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 12190991 | 1.50 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 3964566 | 0.46 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 981510 | 0.20 | 662282 | 453260 | 454864 |

IMPROVED MODEL ORDER 3:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 2956642 | 0.58 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 22269648 | 4.21 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2626087 | 0.56 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 4108078 | 1.01 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 3521775 | 0.60 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 3241074 | 0.89 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1403967 | 0.31 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 5713462 | 1.17 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 5489700 | 0.99 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 9451632 | 2.15 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 5226690 | 1.02 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 792809 | 0.26 | 662282 | 453260 | 454864 |

IMPROVED MODEL ORDER 4:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 2897654 | 0.99 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 24743557 | 4.77 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2764128 | 0.76 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 2951056 | 1.13 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 4039290 | 0.81 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 3478830 | 0.95 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1420455 | 0.36 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 6340685 | 1.43 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 5888814 | 1.09 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 9115022 | 2.85 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 6436408 | 1.28 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 789051 | 0.25 | 662282 | 453260 | 454864 |


ADDITION OF PREDICTOR AND MIXER:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 2532347 | 6.65 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 16677912 | 29.07 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2312235 | 4.56 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 2451525 | 9.74 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 2627239 | 4.00 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 2704594 | 7.02 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1176239 | 2.93 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 4382444 | 9.45 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 4679063 | 5.53 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 7578606 | 21.38 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 3881022 | 6.00 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 548895 | 2.04 | 662282 | 453260 | 454864 |


ENHANCEMENT OF PREDICTOR:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 2487504 | 5.52 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 16177012 | 38.65 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2266677 | 7.14 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 2363763 | 14.94 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 2566923 | 7.07 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 2625088 | 12.52 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1147470 | 4.14 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 4329648 | 15.84 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 4590127 | 10.35 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 7475698 | 36.60 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 3803851 | 11.61 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 531128 | 3.61 | 662282 | 453260 | 454864 |

ADDED MATCH MODEL PREDICTOR:
| File | Original | Isolated | Time (s) | gzip -9 | xz -9 | zstd -19 |
|---|---:|---:|---:|---:|---:|---:|
| dickens | 10192446 | 2407080 | 6.23 | 3851817 | 2830604 | 2850281 |
| mozilla | 51220480 | 14777582 | 30.90 | 18994136 | 13374160 | 15113896 |
| mr | 9970564 | 2251994 | 4.87 | 3673939 | 2750272 | 3112772 |
| nci | 33553445 | 1664838 | 10.97 | 2987531 | 1738884 | 1688918 |
| ooffice | 6152192 | 2443111 | 4.52 | 3090436 | 2426816 | 2598909 |
| osdb | 10085684 | 2580867 | 7.28 | 3716339 | 2849908 | 3098473 |
| reymont | 6627202 | 1122001 | 3.15 | 1820828 | 1317152 | 1347635 |
| samba | 21606400 | 3556987 | 10.50 | 5408268 | 3763616 | 3907287 |
| sao | 7251944 | 4584770 | 6.44 | 5327039 | 4415072 | 5000515 |
| webster | 41458703 | 6928335 | 24.18 | 12061618 | 8385868 | 8695270 |
| x-ray | 8474240 | 3802611 | 6.99 | 6037709 | 4489868 | 5155753 |
| xml | 5345280 | 393187 | 2.38 | 662282 | 453260 | 454864


## MLCM v1 • Speicher und Kompressionszeit

Vergleich mit `7c77d81` unter Windows x86-64 mit Rust 1.99.1 im Release-Build. Der Silesia-Korpus enthält zwölf Dateien mit zusammen 211’938’580 Bytes. Jede Datei wurde einzeln mit einem Codec-Thread verarbeitet. Die Grössen enthalten alle Header. Die RAM-Spitze ist der höchste von Windows gemeldete Peak Working Set eines Encoder-Prozesses. Alle 48 neuen Archive wurden dekomprimiert und byteweise mit der Eingabe verglichen.

| Profil | Blockgrösse | Archivsumme in Bytes | RAM-Spitze in MiB | Grössenänderung |
|---|---:|---:|---:|---:|
| Ausgangsstand | ganze Datei | 42’743’860 | 281,19 | – |
| compact | 8 MiB | 44’217’584 | 49,91 | +3,45 % |
| compact | 64 MiB | 43’769’741 | 99,51 | +2,40 % |
| standard | 64 MiB | 42’744’028 | 183,14 | +168 Bytes |
| max | 64 MiB | 42’465’908 | 294,99 | −0,65 % |

**Standard** erzeugte für alle zwölf Dateien denselben arithmetischen Datenstrom wie der Ausgangsstand. Bei einem Block kostet das neue Format 14 zusätzliche Bytes je Datei. Mehrere Blöcke starten ihr Modell jeweils neu. Die komprimierte Grösse kann dadurch steigen. Das Profil `max` erzielte auf diesem Korpus die kleinste Gesamtausgabe. Die beste Einstellung hängt vom Inhalt ab.

### Laufzeitvergleich

Die Korpusläufe liefen teilweise parallel. Für die Zeiten in dieser Tabelle wurden beide Programme einzeln und abwechselnd auf gleich langen Dateianfängen gestartet. Angegeben sind die Mediane aus fünf Messungen nach einem Aufwärmlauf einschliesslich Prozessstart und Datei-I/O. Die CPU-Zeit umfasst User- und Kernel-Zeit. Alle fünf komprimierten Nutzdatenströme stimmten mit der Referenz überein.

| Eingabe | Zeit alt / standard in ms | CPU alt / standard in ms | RAM alt / standard in MiB |
|---|---:|---:|---:|
| xml, 1 KiB | 32 / 12 | 31 / 16 | 143,12 / 9,70 |
| xml, 32 KiB | 54 / 28 | 47 / 16 | 151,05 / 13,63 |
| xml, 1 MiB | 623 / 541 | 625 / 516 | 160,38 / 122,86 |
| mozilla, 1 MiB | 1’250 / 1’090 | 1’156 / 984 | 161,64 / 123,38 |
| sao, 1 MiB | 1’401 / 1’227 | 1’328 / 1’156 | 161,71 / 123,40 |

### Verwendung und Messung

```powershell
cargo build --release --locked
.\target\release\compressor.exe compress --profile compact --memory 64M input.bin output.cmp
.\target\release\compressor.exe compress -t 8 --memory 512M --block-size 16M input.bin parallel.cmp
.\target\release\compressor.exe decompress -t 2 --memory 512M parallel.cmp restored.bin
.\bench.ps1 -ProfileName standard -Runs 5 -SkipComparisons
.\bench.ps1 -ProfileName compact -Memory 64M -Runs 5 -SkipComparisons
.\bench.ps1 -ProfileName max -Runs 5 -SkipComparisons
```

`-t` begrenzt die Anzahl gleichzeitiger Worker. Die Blockgrenzen sind für dieselbe Eingabe und Blockgrösse unabhängig von der Threadzahl. Standardmässig gelten ein Thread und 512 MiB. `--memory` budgetiert Modelle, Blockpuffer und eine Reserve pro aktivem Worker. Betriebssystem, Laufzeit und Speicherverwaltung beeinflussen den tatsächlichen Prozessspeicher. Passt ein einzelner Block nicht ins Budget, bricht das Programm mit einer Fehlermeldung ab. Zum Dekodieren eines solchen Archivs braucht es ein höheres Budget. Beim Komprimieren lässt sich auch `--block-size` verkleinern. Grössen ohne Suffix sind Bytes, K, M und G sind binär.

`bench.ps1` prüft die SHA-256-Werte der Originale und der rekonstruierten Dateien sowie bei Wiederholungen die Stabilität der Archive. Es fragt den höchsten Arbeitsspeicherstand im Abstand von 5 ms ab. Bei sehr kurzen Prozessen kann die letzte Spitze fehlen. Die Tabelle oben nutzt den nach Prozessende über das offene Windows-Handle gelesenen Spitzenwert. `-Native` baut für die lokale CPU und ermöglicht unter anderem die automatische Vektorisierung der Mixer. `-Prefetch` aktiviert auf x86-64 das Vorladen der ersten Hash-Zeilen. Auf den getesteten Dateien schwankte der Zeitgewinn beider Optionen. Der normale Release-Build bleibt portabel.

### Dateiformat und Kompatibilität

Alle Ganzzahlen stehen in Little Endian. Der Dateikopf enthält die vier Bytes `MLCM`, ein Versionsbyte (1), die Profil-ID (1 standard, 2 compact, 3 max) und die Originallänge als u64. Danach folgen Blöcke bis zur angegebenen Originallänge. Ein Block enthält seine gepackte Länge als u64, die CRC-32/ISO-HDLC als u32 und die gepackten Bytes. Diese beginnen mit der ursprünglichen Blocklänge als u64. Bit 63 kennzeichnet unverändert gespeicherte Daten. Die Prüfsumme umfasst die gepackten Bytes einschliesslich Längenfeld und anschliessend die rekonstruierten Bytes.

Die Version legt die Modellregeln fest. `compact`, `standard` und `max` verwenden 16, 18 und 19 Indexbits pro grosser Kontexttabelle sowie jeweils vier zusätzliche Bits im Match-Modell. Der Decoder liest die Profil-ID aus dem Archiv. Unversionierte Blockarchive des Zwei-Mixer-Stands `7c77d81` lassen sich mit dem bisherigen Modell lesen. Ihnen fehlt die Prüfsumme, und ältere Modellvarianten ohne Versionskennung lassen sich nicht zuverlässig unterscheiden. Neue Blöcke enthalten höchstens 2³² − 1 Originalbytes. Grössere Dateien werden auf mehrere Blöcke verteilt.

### Änderungen je Commit

| Commit | Dateien | Änderung |
|---|---|---|
| `f72cbe4` | `src/arithmetic.rs`, `src/cm.rs` | Längenfeld und Encoder nutzen einen Ausgabepuffer. |
| `df679c8` | `src/blocks.rs`, `src/checksum.rs`, `src/cm.rs`, `src/main.rs` | Version, Profilkennung, Blockprüfung und Lesepfad für den Ausgangsstand. |
| `7fb990f` | `src/model.rs`, `src/hash_table.rs` | Order 0 und 1 adressieren 17 bzw. 4’352 Zeilen direkt. |
| `22c15ae` | `src/apm.rs` | APM speichert u16, rechnet mit u32 und erstellt die Startzeile einmal. |
| `8da9d82` | `src/hash_table.rs`, `src/model.rs`, `src/apm.rs`, `src/match_model.rs`, `src/predictor.rs`, `src/cm.rs` | Bis 32 KiB werden Hash-Gruppen und Match-Positionen nach Bedarf angelegt und APM-Zeilen beim Erstzugriff initialisiert. |
| `fa6294a` | `src/match_model.rs`, `src/cm.rs`, `src/predictor.rs` | Die Match-Suche liest das fertige Präfix direkt aus Eingabe oder Ausgabe. |
| `e94859a` | `src/mixer.rs`, `src/predictor.rs` | Beide Mixer teilen sich alle 17 Eingaben. |
| `9e6214c` | `src/model.rs`, `src/predictor.rs` | Bitbaum, Wort-Hash und Byte-Historie werden gemeinsam fortgeschrieben. |
| `920b875` | `src/blocks.rs`, `src/options.rs`, `src/main.rs` | Feste Blockgrenzen und unabhängige Threadzahl. |
| `8ab631c` | `src/options.rs`, `src/main.rs`, `src/blocks.rs`, `src/cm.rs` und Modellmodule | Drei im Archiv identifizierbare Tabellengrössen. |
| `e8e4da9` | `src/arithmetic.rs`, `src/cm.rs`, `src/blocks.rs` | Bei drohender Vergrösserung der Nutzdaten den Block direkt speichern. |
| `6bf5eff` | `src/blocks.rs`, `src/main.rs`, `src/options.rs`, `src/cm.rs` | Blockweise Ein- und Ausgabe, Speicherbudget, Längenprüfung und Umbenennen der temporären Ausgabe nach Erfolg. |
| `fce0422` | `src/blocks.rs`, `src/cm.rs` | Worker und passende Puffer über mehrere Blöcke verwenden. |
| `124acc6` | `src/counter.rs`, `src/history_map.rs` | Exakte Ganzzahlschritte mit vorberechneten Kehrwerten und gesättigten u8-Zählern. |
| `489146f` | `bench.ps1` | Messwiederholungen, CPU-Zeit, RAM-Spitzen, Hash-Prüfungen und getrennte temporäre Verzeichnisse. |
| `3be6b94` | `Cargo.toml`, `bench.ps1`, `src/hash_table.rs`, `src/model.rs`, `src/predictor.rs` | Lokale SIMD-Builds und optionales Prefetching. |
| `6fdcfa2` | `src/options.rs`, `src/main.rs`, `src/blocks.rs` | 8 MiB Blockgrösse als Standard für compact. |
| `56e459d` | `src/blocks.rs`, `src/main.rs` | Unpassende Puffer vor der neuen Reservierung freigeben und Schutz bestehender Ausgaben testen. |
| `1ef278c` | `bench.ps1` | Die Blockvorgaben der Kommandozeile auch bei Messungen verwenden. |
